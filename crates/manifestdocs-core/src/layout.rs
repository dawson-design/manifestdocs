//! Sorts a tree's files by where they are: node files, nested trees, Markdown, decision
//! records and decision briefs.

use std::collections::BTreeSet;

use crate::config::{self, TreeConfig};
use crate::node::NodeLocation;
use crate::paths::{RepoPath, TreePath};

/// A folder named this holds decision records, so it and everything under it is never a node.
pub(crate) const RECORDS_FOLDER: &str = "decisions";
/// A folder named this holds decision briefs, so it and everything under it is never a node.
pub(crate) const BRIEFS_FOLDER: &str = "briefs";
/// The file in each brief's folder that holds the brief.
pub(crate) const BRIEF_FILE: &str = "brief.md";

/// What a reserved folder holds. When reserved folders nest, the outermost one decides, so
/// `briefs/decisions/` is a brief's folder and `decisions/briefs/` holds records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reserved {
    Records,
    Briefs,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    /// Files in a node file's position, before their frontmatter is read.
    pub node_files: Vec<NodeFile>,
    /// The outermost folders under the root that start their own tree.
    pub nested_trees: Vec<TreePath>,
    /// Markdown in this tree, outside nested trees, including decision records.
    pub markdown: Vec<TreePath>,
    /// The Markdown that `check` inspects for links: the same, without decision records.
    pub checked: Vec<TreePath>,
    /// Every file in this tree outside nested trees and reserved folders.
    pub files: Vec<TreePath>,
    /// Decision records: the Markdown in decision records folders.
    pub records: Vec<TreePath>,
    /// Decision briefs: each `brief.md` in a folder directly under a briefs folder.
    pub briefs: Vec<TreePath>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeFile {
    pub path: TreePath,
    pub location: NodeLocation,
}

pub fn layout(config: &TreeConfig, tree_root: &RepoPath, paths: &BTreeSet<RepoPath>) -> Layout {
    let in_tree: Vec<TreePath> = paths.iter().filter_map(|p| p.in_tree(tree_root)).collect();
    let nested_trees = nested_trees(&in_tree);
    let files: Vec<TreePath> = in_tree
        .into_iter()
        .filter(|file| !nested_trees.iter().any(|tree| file.is_within(tree)))
        .collect();
    let root_file = config.root_node_file();
    let node_files = files
        .iter()
        .filter(|file| reserved(file).is_none())
        .filter_map(|file| {
            let location = node_location(file, &root_file)?;
            Some(NodeFile {
                path: file.clone(),
                location,
            })
        })
        .collect();
    let markdown: Vec<TreePath> = files
        .iter()
        .filter(|file| file.as_str().ends_with(".md"))
        .cloned()
        .collect();
    let (records, checked) = markdown
        .iter()
        .cloned()
        .partition(|file| reserved(file) == Some(Reserved::Records));
    let briefs = markdown
        .iter()
        .filter(|file| is_brief(file))
        .cloned()
        .collect();
    let files = files
        .into_iter()
        .filter(|file| reserved(file).is_none())
        .collect();
    Layout {
        node_files,
        nested_trees,
        markdown,
        checked,
        files,
        records,
        briefs,
    }
}

/// The decision records folder that holds `file`, or `None` when none does, or when an
/// outer briefs folder holds it.
pub fn records_folder(file: &TreePath) -> Option<TreePath> {
    reserved_folder(file).and_then(|(kind, folder)| (kind == Reserved::Records).then_some(folder))
}

/// The briefs folder that holds `file`, or `None` when none does, or when an outer decision
/// records folder holds it.
pub fn briefs_folder(file: &TreePath) -> Option<TreePath> {
    reserved_folder(file).and_then(|(kind, folder)| (kind == Reserved::Briefs).then_some(folder))
}

/// The outermost reserved folder that holds `file`, and what it holds.
pub fn reserved_folder(file: &TreePath) -> Option<(Reserved, TreePath)> {
    let mut outermost = None;
    let mut folder = file.parent();
    while let Some(current) = folder {
        if let Some(kind) = reserved_name(current.file_name()) {
            outermost = Some((kind, current.clone()));
        }
        folder = current.parent();
    }
    outermost
}

fn reserved(file: &TreePath) -> Option<Reserved> {
    reserved_folder(file).map(|(kind, _)| kind)
}

fn reserved_name(name: &str) -> Option<Reserved> {
    match name {
        RECORDS_FOLDER => Some(Reserved::Records),
        BRIEFS_FOLDER => Some(Reserved::Briefs),
        _ => None,
    }
}

// A brief is `briefs/<topic>/brief.md`: one folder below the outermost briefs folder.
fn is_brief(file: &TreePath) -> bool {
    let Some(briefs) = briefs_folder(file) else {
        return false;
    };
    let named_brief = file.file_name() == BRIEF_FILE;
    let topic_parent = file.parent().and_then(|topic| topic.parent());
    let one_below_briefs = topic_parent.as_ref() == Some(&briefs);
    named_brief && one_below_briefs
}

fn nested_trees(files: &[TreePath]) -> Vec<TreePath> {
    let roots: Vec<TreePath> = files
        .iter()
        .filter(|file| file.file_name() == config::FILE_NAME)
        .filter_map(TreePath::parent)
        .filter(|folder| !folder.as_str().is_empty())
        .collect();
    roots
        .iter()
        .filter(|folder| !roots.iter().any(|outer| folder.is_within(outer)))
        .cloned()
        .collect()
}

fn node_location(file: &TreePath, root_file: &TreePath) -> Option<NodeLocation> {
    if file == root_file {
        return Some(NodeLocation::Root);
    }
    let folder = file.parent().filter(|folder| !folder.as_str().is_empty())?;
    let named_after_folder = file.file_name() == format!("{}.md", folder.file_name());
    named_after_folder.then_some(NodeLocation::Folder(folder))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(files: &[&str]) -> BTreeSet<RepoPath> {
        files
            .iter()
            .filter_map(|file| RepoPath::new(file))
            .collect()
    }

    fn tree(file: &str) -> TreePath {
        TreePath::new(file).unwrap()
    }

    fn config() -> TreeConfig {
        config::parse("name: demo\n").unwrap()
    }

    #[test]
    fn lists_each_brief_one_folder_below_a_briefs_folder() {
        let files = paths(&[
            "manifestdocs.yaml",
            "search/search.md",
            "search/briefs/layout/brief.md",
            "search/briefs/layout/answers.md",
            "search/briefs/layout/grid.png",
            "search/briefs/brief.md",
            "search/briefs/layout/old/brief.md",
            "briefs/decisions/brief.md",
            "decisions/briefs/x/brief.md",
        ]);

        let layout = layout(&config(), &RepoPath::default(), &files);

        let briefs: Vec<&str> = layout.briefs.iter().map(TreePath::as_str).collect();
        assert_eq!(
            briefs,
            ["briefs/decisions/brief.md", "search/briefs/layout/brief.md"]
        );
        let files: Vec<&str> = layout.files.iter().map(TreePath::as_str).collect();
        assert_eq!(files, ["manifestdocs.yaml", "search/search.md"]);
    }

    #[test]
    fn lets_the_outermost_reserved_folder_decide() {
        let in_brief = tree("search/briefs/decisions/brief.md");
        let in_records = tree("search/decisions/briefs/2026-11-09-x.md");

        assert_eq!(
            reserved_folder(&in_brief),
            Some((Reserved::Briefs, tree("search/briefs")))
        );
        assert_eq!(records_folder(&in_brief), None);
        assert_eq!(records_folder(&in_records), Some(tree("search/decisions")));
        assert_eq!(briefs_folder(&in_records), None);
        assert_eq!(reserved_folder(&tree("search/notes.md")), None);
    }
}
