//! Tree parsing, links, decision records and briefs, context assembly and checks for Manifest
//! Docs.

pub mod brief;
mod brief_body;
pub mod check;
pub mod config;
pub mod context;
pub mod copied;
mod cross_file;
pub mod decide;
pub mod decisions;
pub mod finding;
pub mod frontmatter;
pub mod id;
pub mod layout;
pub mod link;
pub mod markdown;
pub mod node;
pub mod paths;
pub mod pointer;
pub mod record;
pub mod refs;
pub mod slug;
pub mod stale;
pub mod tokens;
pub mod tree;
pub mod work;
mod yaml;
