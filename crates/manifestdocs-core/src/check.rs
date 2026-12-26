//! What `check` reads, and the findings it returns.

use std::collections::{BTreeMap, BTreeSet};

use crate::brief::{brief_findings, read_briefs};
use crate::config::{self, TreeConfig};
use crate::finding::{Field, Finding, Problem, Severity};
use crate::frontmatter::{self, Key, Split};
use crate::id::NodeId;
use crate::layout::{Layout, NodeFile, layout, reserved_folder};
use crate::link::{LinkTarget, Targets, resolve};
use crate::markdown::{Link, outline};
use crate::node::{NodeLocation, ParsedNode, declared_id, read_node_file, scanned_id};
use crate::paths::{RepoPath, TreePath};
use crate::record::{read_records, record_findings};
use crate::tokens::estimate;
use crate::tree::tree_findings;

/// The files the I/O side reads for the pure core.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// The tree's root folder. Empty when the tree is the repo root.
    pub tree_root: RepoPath,
    /// Every file in the repo that git doesn't ignore.
    pub paths: BTreeSet<RepoPath>,
    /// Every Markdown file under the tree root, plus Markdown outside it that links point into.
    pub markdown: BTreeMap<RepoPath, String>,
    /// The Markdown files under the tree root that aren't UTF-8, so aren't in `markdown`.
    pub unreadable: BTreeSet<RepoPath>,
}

/// What a path names in a snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listed {
    File,
    /// A folder that holds at least one listed file, or the tree root.
    Folder,
}

impl Snapshot {
    /// What `path`, a path in the tree, names, or `None` when the snapshot has no such file
    /// or folder. A folder with no files in it isn't listed, as in git.
    pub fn listed(&self, path: &TreePath) -> Option<Listed> {
        if path.as_str().is_empty() {
            return Some(Listed::Folder);
        }
        let path = self.tree_root.join(path.as_str())?;
        if self.paths.contains(&path) {
            return Some(Listed::File);
        }
        let folder = format!("{}/", path.as_str());
        let mut files = self.paths.iter();
        files
            .any(|file| file.as_str().starts_with(&folder))
            .then_some(Listed::Folder)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub nodes: usize,
    /// Sorted by file, then line.
    pub findings: Vec<Finding>,
}

impl Report {
    pub fn has_errors(&self) -> bool {
        self.findings
            .iter()
            .any(|finding| finding.problem.severity() == Severity::Error)
    }
}

/// The Markdown files `check` reads: every one in the tree, outside nested trees.
pub fn markdown_to_read(
    config: &TreeConfig,
    tree_root: &RepoPath,
    paths: &BTreeSet<RepoPath>,
) -> Vec<RepoPath> {
    let layout = layout(config, tree_root, paths);
    let markdown = layout.markdown.iter();
    markdown
        .filter_map(|file| tree_root.join(file.as_str()))
        .collect()
}

pub fn check(config: &TreeConfig, snapshot: &Snapshot) -> Report {
    let layout = layout(config, &snapshot.tree_root, &snapshot.paths);
    let nodes: Vec<ParsedNode> = layout
        .node_files
        .iter()
        .filter_map(|file| read_node(config, snapshot, file))
        .collect();
    let mut findings = layout_findings(config, &layout, &nodes);
    findings.extend(not_utf8(snapshot));
    findings.extend(nodes.iter().flat_map(|node| node.findings.iter().cloned()));
    findings.extend(tree_findings(&nodes));
    findings.extend(oversized_nodes(config, snapshot, &nodes));
    findings.extend(stray_node_ids(snapshot, &layout));
    findings.extend(broken_links(snapshot, &layout));
    let records = read_records(config, snapshot);
    findings.extend(
        records
            .iter()
            .flat_map(|record| record.findings.iter().cloned()),
    );
    findings.extend(record_findings(&records, &nodes));
    let briefs = read_briefs(config, snapshot);
    findings.extend(
        briefs
            .iter()
            .flat_map(|brief| brief.findings.iter().cloned()),
    );
    findings.extend(brief_findings(&briefs, &nodes));
    findings.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    Report {
        nodes: nodes.iter().filter(|node| node.id.is_some()).count(),
        findings,
    }
}

pub(crate) fn read_node(
    config: &TreeConfig,
    snapshot: &Snapshot,
    file: &NodeFile,
) -> Option<ParsedNode> {
    let text = markdown(snapshot, &file.path)?;
    read_node_file(&file.path, file.location.clone(), text, config)
}

pub(crate) fn markdown<'a>(snapshot: &'a Snapshot, file: &TreePath) -> Option<&'a str> {
    let path = snapshot.tree_root.join(file.as_str())?;
    snapshot.markdown.get(&path).map(String::as_str)
}

/// Markdown outside the files `markdown_to_read` names that links point into with an anchor.
/// The I/O side reads these as well, so their anchors can be checked.
pub fn outside_anchor_targets(config: &TreeConfig, snapshot: &Snapshot) -> BTreeSet<RepoPath> {
    let layout = layout(config, &snapshot.tree_root, &snapshot.paths);
    let links = layout
        .checked
        .iter()
        .flat_map(|file| resolved_links(snapshot, file));
    links
        .filter_map(|(_, target)| match target? {
            LinkTarget::Local {
                path,
                anchor: Some(_),
            } => Some(path),
            _ => None,
        })
        .filter(|path| path.as_str().ends_with(".md"))
        .filter(|path| snapshot.paths.contains(path) && !snapshot.markdown.contains_key(path))
        .filter(|path| !snapshot.unreadable.contains(path))
        .collect()
}

fn broken_links(snapshot: &Snapshot, layout: &Layout) -> Vec<Finding> {
    let targets = Targets::new(&snapshot.paths, &snapshot.markdown);
    let checked = layout.checked.iter();
    checked
        .flat_map(|file| broken_links_in(snapshot, &targets, file))
        .collect()
}

fn broken_links_in(snapshot: &Snapshot, targets: &Targets, file: &TreePath) -> Vec<Finding> {
    let links = resolved_links(snapshot, file).into_iter();
    links
        .filter_map(|(link, target)| {
            let problem = link_problem(&link.target, target, targets, file)?;
            Some(Finding {
                file: file.clone(),
                line: Some(link.line),
                problem,
            })
        })
        .collect()
}

fn link_problem(
    written: &str,
    target: Option<LinkTarget>,
    targets: &Targets,
    file: &TreePath,
) -> Option<Problem> {
    match target {
        None => Some(Problem::BrokenLink(written.to_owned())),
        Some(LinkTarget::External(_)) => None,
        Some(LinkTarget::Local { path, .. }) if !targets.exists(&path) => {
            Some(Problem::BrokenLink(written.to_owned()))
        }
        Some(LinkTarget::Local {
            path,
            anchor: Some(anchor),
        }) if !targets.has_anchor(&path, &anchor) => Some(Problem::MissingAnchor {
            path: shown_path(written, file),
            anchor,
        }),
        Some(LinkTarget::Local { .. }) => None,
    }
}

// A link to an anchor in the same file names the file, so the message says where to look.
fn shown_path(written: &str, file: &TreePath) -> String {
    let path = written.split(['#', '?']).next().unwrap_or_default();
    if path.is_empty() {
        file.file_name().to_owned()
    } else {
        path.to_owned()
    }
}

/// The links in `file`'s body, each with what it resolves to.
fn resolved_links(snapshot: &Snapshot, file: &TreePath) -> Vec<(Link, Option<LinkTarget>)> {
    let (Some(text), Some(from)) = (
        markdown(snapshot, file),
        snapshot.tree_root.join(file.as_str()),
    ) else {
        return Vec::new();
    };
    let (body, first_line) = frontmatter::body(text);
    let links = outline(body, first_line).links.into_iter();
    links
        .map(|link| {
            let target = resolve(&link.target, &from);
            (link, target)
        })
        .collect()
}

// `context` includes a node and every ancestor in full, so a large node grows the context
// of every node below it. A node with no child nodes is loaded in full only as the target.
fn oversized_nodes(config: &TreeConfig, snapshot: &Snapshot, nodes: &[ParsedNode]) -> Vec<Finding> {
    let limit = config.node_tokens.get();
    let folders: Vec<TreePath> = nodes
        .iter()
        .filter(|node| node.id.is_some())
        .map(|node| node.location.folder())
        .collect();
    let has_children = |node: &&ParsedNode| {
        let folder = node.location.folder();
        folders.iter().any(|other| other.is_within(&folder))
    };
    nodes
        .iter()
        .filter(|node| node.id.is_some())
        .filter(has_children)
        .filter_map(|node| {
            let (body, _) = frontmatter::body(markdown(snapshot, &node.file)?);
            let tokens = estimate(body.trim());
            (tokens > limit).then(|| Finding {
                file: node.file.clone(),
                line: None,
                problem: Problem::NodeTooLarge { tokens, limit },
            })
        })
        .collect()
}

// One file saved as UTF-16 mustn't hide the findings in every other file.
fn not_utf8(snapshot: &Snapshot) -> Vec<Finding> {
    let unreadable = snapshot.unreadable.iter();
    unreadable
        .filter_map(|path| path.in_tree(&snapshot.tree_root))
        .map(|file| Finding {
            file,
            line: None,
            problem: Problem::NotUtf8,
        })
        .collect()
}

// A node ID outside a node file usually means a folder was renamed without its node file.
// Under a reserved folder it means a node that the folder's name drops from the tree, such
// as a feature called Briefs.
fn stray_node_ids(snapshot: &Snapshot, layout: &Layout) -> Vec<Finding> {
    let node_files: BTreeSet<&TreePath> = layout.node_files.iter().map(|f| &f.path).collect();
    let others = layout
        .markdown
        .iter()
        .filter(|file| !node_files.contains(file));
    others
        .filter_map(|file| {
            let (id, line) = stray_id(file, markdown(snapshot, file)?)?;
            Some(Finding {
                file: file.clone(),
                line: Some(line),
                problem: stray_node_id(file, id),
            })
        })
        .collect()
}

/// The node ID in `text`, the Markdown of `file`, and its line. Frontmatter that never closes
/// is read only under a reserved folder, where nothing else reports the node.
fn stray_id(file: &TreePath, text: &str) -> Option<(NodeId, u32)> {
    match frontmatter::split(text) {
        Split::Absent => None,
        Split::Unclosed { keys } => {
            reserved_folder(file)?;
            Some((scanned_id(&keys)?, id_line(&keys)))
        }
        Split::Present(frontmatter) => {
            Some((declared_id(&frontmatter)?, id_line(&frontmatter.keys)))
        }
    }
}

fn id_line(keys: &[Key]) -> u32 {
    let key = keys.iter().find(|key| key.name == Field::Id.name());
    key.map_or(1, |key| key.line)
}

fn stray_node_id(file: &TreePath, id: NodeId) -> Problem {
    match reserved_folder(file) {
        Some((_, folder)) => Problem::NodeInReservedFolder {
            id,
            folder: folder.file_name().to_owned(),
        },
        None => Problem::NodeIdOutsideNodeFile(id),
    }
}

fn layout_findings(config: &TreeConfig, layout: &Layout, nodes: &[ParsedNode]) -> Vec<Finding> {
    let nested = layout.nested_trees.iter().map(|folder| Finding {
        file: folder.clone(),
        line: None,
        problem: Problem::NestedTreeSkipped,
    });
    let has_root = nodes
        .iter()
        .any(|node| node.location == NodeLocation::Root && node.id.is_some());
    let no_root = (!has_root).then(|| Finding {
        file: TreePath::new(config::FILE_NAME).unwrap_or_default(),
        line: None,
        problem: Problem::NoRootNode {
            expected: config.root_node_file(),
        },
    });
    nested.chain(no_root).collect()
}
