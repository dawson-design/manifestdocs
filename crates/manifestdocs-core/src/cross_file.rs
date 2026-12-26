//! Rules that span files with frontmatter. Decision records (`record.rs`) and briefs
//! (`brief.rs`) each have IDs that must be unique, and name a node that must own the reserved
//! folder they're in.

use std::collections::{BTreeMap, BTreeSet};

use crate::finding::{Field, Finding, Problem};
use crate::frontmatter::Key;
use crate::id::NodeId;
use crate::node::{OPENING_LINE, ParsedNode};
use crate::paths::TreePath;

/// A parsed file whose findings point at its frontmatter fields.
pub(crate) trait FrontmatterFile {
    fn file(&self) -> &TreePath;

    /// The frontmatter's top-level keys.
    fn keys(&self) -> &[Key];

    /// The line of `field`'s key, or the opening `---` when the field is absent.
    fn field_line(&self, field: Field) -> u32 {
        let key = self.keys().iter().find(|key| key.name == field.name());
        key.map_or(OPENING_LINE, |key| key.line)
    }

    /// `problem`, reported on `field`'s line of this file.
    fn field_finding(&self, field: Field, problem: Problem) -> Finding {
        Finding {
            file: self.file().clone(),
            line: Some(self.field_line(field)),
            problem,
        }
    }
}

/// The files that share a key, one group per key, in key order. Files without a key are
/// left out.
pub(crate) fn groups<'a, T, K: Ord>(
    files: impl Iterator<Item = &'a T>,
    key: impl Fn(&'a T) -> Option<K>,
) -> Vec<Vec<&'a T>> {
    let mut index: BTreeMap<K, Vec<&T>> = BTreeMap::new();
    for file in files {
        if let Some(key) = key(file) {
            index.entry(key).or_default().push(file);
        }
    }
    index.into_values().collect()
}

/// For each group of more than one file, a finding on `field` of each file that names
/// another file in the group.
pub(crate) fn each_names_another<'a, T: FrontmatterFile + 'a>(
    groups: impl Iterator<Item = Vec<&'a T>>,
    field: Field,
    problem: impl Fn(TreePath) -> Problem,
) -> Vec<Finding> {
    let problem = &problem;
    let shared = groups.filter(|files| files.len() > 1);
    shared
        .flat_map(|files| {
            let others = files.clone();
            files.into_iter().map(move |file| {
                let other = others.iter().find(|other| other.file() != file.file());
                let also_in = other.map(|other| other.file().clone()).unwrap_or_default();
                file.field_finding(field, problem(also_in))
            })
        })
        .collect()
}

/// Why a file's `node` doesn't own the reserved folder the file is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NodeMismatch {
    /// No node in the tree has the ID.
    NotFound,
    /// The node exists, but the nearest node above the folder is another one.
    WrongFolder,
}

/// The tree's nodes by folder, for finding the node that owns a reserved folder.
pub(crate) struct NodeFolders<'a> {
    folders: BTreeMap<TreePath, &'a NodeId>,
    ids: BTreeSet<&'a NodeId>,
}

impl<'a> NodeFolders<'a> {
    pub(crate) fn new(nodes: &'a [ParsedNode]) -> Self {
        let folders: BTreeMap<TreePath, &NodeId> = nodes
            .iter()
            .filter_map(|node| Some((node.location.folder(), node.id.as_ref()?)))
            .collect();
        let ids = folders.values().copied().collect();
        Self { folders, ids }
    }

    /// How `node` fails to own `reserved`, a `decisions/` or `briefs/` folder, or `None`
    /// when it owns it. A folder with no parent is never a mismatch.
    pub(crate) fn mismatch(&self, node: &NodeId, reserved: &TreePath) -> Option<NodeMismatch> {
        if !self.ids.contains(node) {
            return Some(NodeMismatch::NotFound);
        }
        let owner = self.nearest(reserved.parent()?);
        (owner != Some(node)).then_some(NodeMismatch::WrongFolder)
    }

    fn nearest(&self, folder: TreePath) -> Option<&'a NodeId> {
        let mut folder = Some(folder);
        while let Some(current) = folder {
            if let Some(id) = self.folders.get(&current) {
                return Some(id);
            }
            folder = current.parent();
        }
        None
    }
}
