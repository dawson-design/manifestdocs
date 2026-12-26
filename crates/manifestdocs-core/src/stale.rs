//! `stale`: the open issues linked to each node, the docs version each was planned against,
//! and the files each node owns, for the binary to compare in the docs clone's history.

use std::collections::{BTreeMap, BTreeSet};

use crate::check::Snapshot;
use crate::config;
use crate::frontmatter::{Split, Value, split, values};
use crate::id::NodeId;
use crate::layout::reserved_folder;
use crate::paths::{RepoPath, TreePath};
use crate::refs::IssueRef;
use crate::tree::{Entry, Tree};
use crate::work::{
    Fetched, Issue, IssueBody, IssueKey, IssueLinks, IssueState, SubIssue, Takeovers, Unreadable,
    entry_work, takeovers,
};

/// The docs version an issue was planned against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Baseline {
    /// The commit its `spec-ref:` line names, as written.
    SpecRef(String),
    /// No `spec-ref:` line: the docs' default branch when the issue was created, at this
    /// RFC 3339 time.
    Created(String),
}

/// An issue linked to a node: listed in its `work`, a sub-issue of one, or naming the node in
/// a `feature:` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Linked<'a> {
    Open {
        node: &'a Entry,
        issue: &'a Issue,
        baseline: Baseline,
    },
    /// An issue `gh` couldn't read. `reference` is `None` for a sub-issue GitHub listed but
    /// couldn't return.
    Unread {
        node: &'a Entry,
        reference: Option<IssueRef>,
        why: &'a Unreadable,
    },
}

/// The issues to read from GitHub, with their sub-issues: every node's `work`, even a node
/// with frontmatter errors, and each issue in `named` whose `feature:` line names a node in
/// the tree.
pub fn issues_to_read(tree: &Tree, snapshot: &Snapshot, named: &[IssueBody]) -> Vec<IssueRef> {
    let entries = tree.entries.values();
    let work = entries.flat_map(|entry| entry_work(snapshot, entry));
    let by_node = named_by_node(tree, named);
    let named = by_node.into_values().flatten().cloned();
    work.chain(named).collect()
}

/// The issues in `named` whose `feature:` line names a node in the tree, by node.
fn named_by_node<'a>(tree: &Tree, named: &'a [IssueBody]) -> BTreeMap<NodeId, Vec<&'a IssueRef>> {
    let ids: BTreeSet<&NodeId> = tree.entries.values().map(|entry| &entry.id).collect();
    let mut by_node: BTreeMap<NodeId, Vec<&IssueRef>> = BTreeMap::new();
    for found in named {
        let Some(id) = IssueLinks::parse(&found.body).feature else {
            continue;
        };
        if ids.contains(&id) {
            by_node.entry(id).or_default().push(&found.issue);
        }
    }
    by_node
}

/// Each node's linked issues, nodes in outline order, each node's `work` then the issues that
/// name it, each followed by its sub-issues. A sub-issue that a deeper node lists in `work`
/// belongs to that node, with its sub-issues, even when that node has frontmatter errors.
/// Closed issues are left out, and an issue reached twice for one node is listed once.
pub fn linked_issues<'a>(
    tree: &'a Tree,
    snapshot: &Snapshot,
    fetched: &'a Fetched,
    named: &'a [IssueBody],
) -> Vec<Linked<'a>> {
    let by_node = named_by_node(tree, named);
    let mut linked = Vec::new();
    for (_, entry) in tree.outline(&TreePath::default(), None) {
        let work = entry_work(snapshot, entry);
        let named = by_node.get(&entry.id).into_iter().flatten().copied();
        let walk = Walk {
            node: entry,
            fetched,
            takeovers: takeovers(tree, snapshot, entry),
        };
        let mut seen = BTreeSet::new();
        for root in work.iter().chain(named) {
            walk.visit(root, true, &mut seen, &mut linked);
        }
    }
    linked
}

struct Walk<'a> {
    node: &'a Entry,
    fetched: &'a Fetched,
    takeovers: Takeovers<'a>,
}

impl<'a> Walk<'a> {
    fn visit(
        &self,
        reference: &IssueRef,
        root: bool,
        seen: &mut BTreeSet<IssueKey>,
        linked: &mut Vec<Linked<'a>>,
    ) {
        let key = IssueKey::from(reference);
        if (!root && self.takeovers.contains_key(&key)) || !seen.insert(key.clone()) {
            return;
        }
        // `fetch_hierarchy` reads every issue it's given, so a missing one isn't expected.
        match self.fetched.get(&key) {
            Some(Ok(issue)) => self.push(issue, seen, linked),
            Some(Err(why)) => linked.push(self.unread(Some(reference), why)),
            None => {}
        }
    }

    /// `issue`, when it's open, then its sub-issues.
    fn push(&self, issue: &'a Issue, seen: &mut BTreeSet<IssueKey>, linked: &mut Vec<Linked<'a>>) {
        // `stale` reads issues with their text, so an open issue always has a baseline.
        if let (IssueState::Open, Some(baseline)) = (issue.state, baseline(issue)) {
            linked.push(Linked::Open {
                node: self.node,
                issue,
                baseline,
            });
        }
        for sub in &issue.sub_issues {
            match sub {
                SubIssue::Issue(sub) => self.visit(sub, false, seen, linked),
                SubIssue::Unreadable(why) => linked.push(self.unread(None, why)),
            }
        }
    }

    fn unread(&self, reference: Option<&IssueRef>, why: &'a Unreadable) -> Linked<'a> {
        Linked::Unread {
            node: self.node,
            reference: reference.cloned(),
            why,
        }
    }
}

fn baseline(issue: &Issue) -> Option<Baseline> {
    let text = issue.text.as_ref()?;
    Some(match IssueLinks::parse(&text.body).spec_ref {
        Some(spec_ref) => Baseline::SpecRef(spec_ref),
        None => Baseline::Created(text.created_at.clone()),
    })
}

/// The files a node owns, from the repo root: everything under its folder except deeper
/// nodes' folders, nested trees, decision records folders and the tree's config. Listing a
/// folder rather than its files catches files added or deleted since.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watched {
    pub folder: RepoPath,
    pub excluded: Vec<RepoPath>,
}

/// A version of the tree: the nodes read from it, and its files.
#[derive(Clone, Copy)]
pub struct Version<'a> {
    pub tree: &'a Tree,
    pub snapshot: &'a Snapshot,
}

/// The files `entry` owns in `head`. The deeper nodes, nested trees, records folders and
/// briefs folders at `baseline`, the version an issue was planned against, are left out too,
/// so one that moved since isn't read as the node's own files deleted.
pub fn watched(entry: &Entry, head: Version, baseline: Option<Version>) -> Watched {
    let folder = entry.location.folder();
    let mut excluded = not_owned(head);
    excluded.extend(baseline.map(not_owned).into_iter().flatten());
    excluded.extend(TreePath::new(config::FILE_NAME));
    excluded.retain(|path| path.is_within(&folder));
    let tree_root = &head.snapshot.tree_root;
    let repo_path = |path: &TreePath| tree_root.join(path.as_str());
    Watched {
        folder: repo_path(&folder).unwrap_or_else(|| tree_root.clone()),
        excluded: excluded.iter().filter_map(repo_path).collect(),
    }
}

/// The folders in `version` that the node above them doesn't own: nodes' folders, nested
/// trees, decision records folders and briefs folders. A node is a node file whose `id` parses, as `tree`
/// reads it.
fn not_owned(version: Version) -> BTreeSet<TreePath> {
    let Version { tree, snapshot } = version;
    let nodes = tree.entries.values().map(|entry| entry.location.folder());
    let in_tree = snapshot.paths.iter();
    let in_tree = in_tree.filter_map(|path| path.in_tree(&snapshot.tree_root));
    let reserved = in_tree.filter_map(|file| reserved_folder(&file).map(|(_, folder)| folder));
    let nested = tree.nested_trees.iter().cloned();
    nodes.chain(nested).chain(reserved).collect()
}

/// Whether `spec_ref` can be a commit ID: 4 to 64 hex digits, so a branch name or an
/// expression such as `HEAD~1` isn't read as one.
pub fn is_commit_id(spec_ref: &str) -> bool {
    let hex = spec_ref.bytes().all(|byte| byte.is_ascii_hexdigit());
    hex && (4..=64).contains(&spec_ref.len())
}

/// Whether two versions of a node file differ only in the `work` field's value. Planning
/// sets an issue's `spec-ref` and then adds the issue to `work`, which mustn't make it
/// stale. Frontmatter that doesn't parse, or a field whose value can't be compared, such as
/// a mapping, counts as a change.
pub fn only_work_changed(before: &str, after: &str) -> bool {
    match (without_work(before), without_work(after)) {
        (Some(before), Some(after)) => before == after,
        _ => false,
    }
}

/// The frontmatter's fields other than `work`, and the body.
fn without_work(text: &str) -> Option<(BTreeMap<String, Value>, &str)> {
    let Split::Present(frontmatter) = split(text) else {
        return None;
    };
    let mut fields = values(frontmatter.yaml).ok()?;
    fields.remove("work");
    let comparable = !fields.values().any(|value| *value == Value::Other);
    comparable.then_some((fields, frontmatter.body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sees_when_only_the_work_list_changed() {
        let file = |work: &str, rest: &str| {
            format!("---\nid: fd-000002\ntitle: \"Search\"\n{work}\n{rest}---\n\n# Search\n")
        };
        let before = file("work: []", "");
        for after in [
            file("work: [acme/docs#41]", ""),
            file("work:\n  - acme/docs#41\n  - acme/docs#42", ""),
        ] {
            assert!(only_work_changed(&before, &after), "{after}");
        }
        for after in [
            format!("{}More.\n", file("work: [acme/docs#41]", "")),
            file("work: [acme/docs#41]", "status: approved\n"),
            file("work: []", "extra:\n  a: 1\n"),
            "# Search\n".to_owned(),
        ] {
            assert!(!only_work_changed(&before, &after), "{after}");
        }
        let unparsable = file("work: [", "");
        assert!(!only_work_changed(&unparsable, &unparsable));
    }

    #[test]
    fn reads_only_hex_commit_ids_as_spec_refs() {
        for spec_ref in ["4f1c", "4f1c2ab", &"a".repeat(40), &"A".repeat(64)] {
            assert!(is_commit_id(spec_ref), "{spec_ref}");
        }
        for spec_ref in ["4f1", "main", "HEAD~1", "4f1c2ab^", &"a".repeat(65)] {
            assert!(!is_commit_id(spec_ref), "{spec_ref}");
        }
    }
}
