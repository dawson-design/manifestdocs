//! Decision briefs: the `brief.md` in each folder under a node's `briefs/` folder. This file
//! holds the brief's types and reads its frontmatter; `brief_body.rs` reads its questions, and
//! `check` reports what both find.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::num::NonZeroU32;

use crate::brief_body::read_body;
use crate::check::{Snapshot, markdown};
use crate::config::TreeConfig;
use crate::cross_file::{FrontmatterFile, NodeFolders, NodeMismatch, each_names_another, groups};
use crate::finding::{Field, Finding, Problem};
use crate::frontmatter::{self, Frontmatter, Key, Split, Value};
use crate::id::NodeId;
use crate::layout::{briefs_folder, layout};
use crate::node::{
    NonEmptyString, OPENING_LINE, ParsedNode, Reader, file_line, scanned_text, value,
};
use crate::paths::TreePath;
use crate::record::{Date, Topic, is_lowercase_hex};
use crate::yaml;

/// A brief ID: `br-` and exactly 7 lowercase hex characters.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BriefId(String);

/// A question's ID: `D` and a number from 1, with no leading zero. Unique in its brief.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct QuestionId(String);

/// An option's ID: one lowercase letter, unique in its question.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OptionId(char);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BriefStatus {
    Open,
    Decided,
    Withdrawn,
    Superseded,
}

/// How many options a question takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    One,
    Any,
}

/// What an option's evidence is, so the engineer knows whether to judge direction or detail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    Sketch,
    Mockup,
    Prototype,
    Spike,
    Measurement,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Brief {
    pub id: BriefId,
    /// Must be the node whose `briefs/` folder holds the brief.
    pub node: NodeId,
    pub title: NonEmptyString,
    /// Kebab case, the same as the brief's folder name.
    pub topic: Topic,
    pub status: BriefStatus,
    /// 1 when the frontmatter leaves it out.
    pub round: NonZeroU32,
    pub supersedes: Option<BriefId>,
    pub date: Date,
    /// The Markdown before the first question.
    pub intro: String,
    /// In file order. A brief that passes `check` has at least one.
    pub questions: Vec<Question>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub id: QuestionId,
    /// The heading after `D1. `.
    pub text: NonEmptyString,
    /// The file line of the question's heading.
    pub line: u32,
    /// The work waiting on the answer.
    pub blocks: Option<String>,
    pub pick: Pick,
    /// Whether the page offers a free-text answer.
    pub other: bool,
    pub reversible: Option<bool>,
    /// What the answer must achieve.
    pub drivers: Vec<String>,
    /// Markdown: reference material, never a choice.
    pub context: String,
    /// The Markdown after **Recommendation.**
    pub recommendation: Option<String>,
    /// In file order. A question that passes `check` has at least two, and at most one is
    /// recommended.
    pub options: Vec<Choice>,
}

/// One option in a question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub id: OptionId,
    pub label: NonEmptyString,
    /// The heading ends with `(recommended)`.
    pub recommended: bool,
    pub evidence: Option<Evidence>,
    /// Markdown: trade-offs and media.
    pub detail: String,
}

/// A `brief.md`, read whether or not its frontmatter is valid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedBrief {
    pub file: TreePath,
    /// Set whenever the `id` parses, even if another field doesn't, so references to it resolve.
    pub id: Option<BriefId>,
    pub brief: Option<Brief>,
    pub findings: Vec<Finding>,
    /// The frontmatter's top-level keys, so tree-wide problems can point at a field's line.
    pub keys: Vec<Key>,
}

impl BriefId {
    pub fn parse(text: &str) -> Option<Self> {
        let hex = text.strip_prefix("br-")?;
        (hex.len() == 7 && is_lowercase_hex(hex)).then(|| Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl QuestionId {
    pub fn parse(text: &str) -> Option<Self> {
        let number = text.strip_prefix('D')?;
        let digits = !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit());
        (digits && !number.starts_with('0')).then(|| Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl OptionId {
    pub fn parse(letter: char) -> Option<Self> {
        letter.is_ascii_lowercase().then_some(Self(letter))
    }

    pub fn as_char(self) -> char {
        self.0
    }
}

/// `yes` or `no`, as a fact's value.
pub(crate) fn parse_yes_no(text: &str) -> Option<bool> {
    match text {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    }
}

impl BriefStatus {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "open" => Some(Self::Open),
            "decided" => Some(Self::Decided),
            "withdrawn" => Some(Self::Withdrawn),
            "superseded" => Some(Self::Superseded),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Decided => "decided",
            Self::Withdrawn => "withdrawn",
            Self::Superseded => "superseded",
        }
    }
}

impl Pick {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "one" => Some(Self::One),
            "any" => Some(Self::Any),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::One => "one",
            Self::Any => "any",
        }
    }
}

impl Evidence {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "sketch" => Some(Self::Sketch),
            "mockup" => Some(Self::Mockup),
            "prototype" => Some(Self::Prototype),
            "spike" => Some(Self::Spike),
            "measurement" => Some(Self::Measurement),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sketch => "sketch",
            Self::Mockup => "mockup",
            Self::Prototype => "prototype",
            Self::Spike => "spike",
            Self::Measurement => "measurement",
        }
    }
}

impl fmt::Display for BriefId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for QuestionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for OptionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Every brief in the tree whose `brief.md` is in the snapshot.
pub fn read_briefs(config: &TreeConfig, snapshot: &Snapshot) -> Vec<ParsedBrief> {
    let layout = layout(config, &snapshot.tree_root, &snapshot.paths);
    let briefs = layout.briefs.iter();
    briefs
        .filter_map(|file| read_brief_file(file, markdown(snapshot, file)?))
        .collect()
}

/// Reads one `brief.md`. `None` when it has no frontmatter, which makes it not a brief.
pub fn read_brief_file(file: &TreePath, text: &str) -> Option<ParsedBrief> {
    let parsed = match frontmatter::split(text) {
        Split::Absent => return None,
        // The scanned `id` keeps the brief indexed, so one deleted line doesn't hide it.
        Split::Unclosed { keys } => ParsedBrief {
            file: file.clone(),
            id: scanned_id(&keys),
            brief: None,
            findings: vec![Finding {
                file: file.clone(),
                line: Some(OPENING_LINE),
                problem: Problem::UnparsableFrontmatter("no closing `---` line".into()),
            }],
            keys,
        },
        Split::Present(frontmatter) => parse_brief(file, &frontmatter),
    };
    Some(parsed)
}

// The body is read even when the frontmatter fails, so its problems show in the same run.
fn parse_brief(file: &TreePath, frontmatter: &Frontmatter) -> ParsedBrief {
    let mut reader = Reader {
        file,
        frontmatter,
        findings: Vec::new(),
    };
    let (id, head) = match frontmatter::values(frontmatter.yaml) {
        Ok(values) => fields(&mut reader, &values),
        Err(error) => {
            let problem = Problem::UnparsableFrontmatter(yaml::error_message(&error));
            reader.report(file_line(&error), problem);
            reader.check_quoting(Field::Title);
            (scanned_id(&frontmatter.keys), None)
        }
    };
    let body = read_body(frontmatter.body, frontmatter.body_line);
    for (line, problem) in body.problems {
        reader.report(line, problem);
    }
    let brief = head.map(|head| head.into_brief(body.intro, body.questions));
    ParsedBrief {
        file: file.clone(),
        id,
        brief,
        findings: reader.findings,
        keys: frontmatter.keys.clone(),
    }
}

fn scanned_id(keys: &[Key]) -> Option<BriefId> {
    BriefId::parse(scanned_text(keys, Field::Id)?)
}

/// A brief's frontmatter, once every field is valid.
struct Head {
    id: BriefId,
    node: NodeId,
    title: NonEmptyString,
    topic: Topic,
    status: BriefStatus,
    round: NonZeroU32,
    supersedes: Option<BriefId>,
    date: Date,
}

impl Head {
    fn into_brief(self, intro: String, questions: Vec<Question>) -> Brief {
        Brief {
            id: self.id,
            node: self.node,
            title: self.title,
            topic: self.topic,
            status: self.status,
            round: self.round,
            supersedes: self.supersedes,
            date: self.date,
            intro,
            questions,
        }
    }
}

const BRIEF_FIELDS: [Field; 8] = [
    Field::Id,
    Field::Node,
    Field::Title,
    Field::Topic,
    Field::Status,
    Field::Round,
    Field::Supersedes,
    Field::Date,
];

fn fields(
    reader: &mut Reader,
    values: &BTreeMap<String, Value>,
) -> (Option<BriefId>, Option<Head>) {
    reader.unknown_fields(values, &BRIEF_FIELDS);
    let id = parsed(reader, values, Field::Id, BriefId::parse);
    let node = parsed(reader, values, Field::Node, NodeId::parse);
    let title = reader.quoted_text(Field::Title, values);
    let topic = parsed(reader, values, Field::Topic, Topic::parse);
    let status = parsed(reader, values, Field::Status, BriefStatus::parse);
    let round = value(values, Field::Round);
    let round = reader.optional_parsed(Field::Round, round, parse_round, malformed);
    let supersedes = value(values, Field::Supersedes);
    let supersedes =
        reader.optional_parsed(Field::Supersedes, supersedes, BriefId::parse, malformed);
    let date = parsed(reader, values, Field::Date, Date::parse);
    let head = || {
        Some(Head {
            id: id.clone()?,
            node: node?,
            title: title?,
            topic: topic?,
            status: status?,
            round: round.ok()?.unwrap_or(NonZeroU32::MIN),
            supersedes: supersedes.ok()?,
            date: date?,
        })
    };
    let head = head();
    (id, head)
}

fn parse_round(text: &str) -> Option<NonZeroU32> {
    let digits = text.bytes().all(|byte| byte.is_ascii_digit());
    digits.then(|| text.parse().ok()).flatten()
}

/// A required text field, parsed by `parse`, with a brief's problem for text that doesn't.
fn parsed<T>(
    reader: &mut Reader,
    values: &BTreeMap<String, Value>,
    field: Field,
    parse: fn(&str) -> Option<T>,
) -> Option<T> {
    reader.parsed(field, value(values, field), parse, malformed)
}

fn malformed(field: Field, text: &str) -> Problem {
    match field {
        Field::Id | Field::Supersedes => Problem::MalformedBriefId(text.to_owned()),
        Field::Node => Problem::MalformedId(text.to_owned()),
        Field::Status => Problem::UnknownBriefStatus(text.to_owned()),
        _ => Problem::WrongType {
            field,
            expected: field.expected(),
        },
    }
}

impl FrontmatterFile for ParsedBrief {
    fn file(&self) -> &TreePath {
        &self.file
    }

    fn keys(&self) -> &[Key] {
        &self.keys
    }
}

/// The rules across briefs: unique IDs, a `node` that exists and owns the brief's folder, a
/// `supersedes` that resolves, and a `topic` that names the brief's folder.
pub fn brief_findings(briefs: &[ParsedBrief], nodes: &[ParsedNode]) -> Vec<Finding> {
    let mut findings = duplicate_ids(briefs);
    findings.extend(node_problems(briefs, nodes));
    findings.extend(missing_predecessors(briefs));
    findings.extend(topic_mismatches(briefs));
    findings
}

fn duplicate_ids(briefs: &[ParsedBrief]) -> Vec<Finding> {
    let groups = groups(briefs.iter(), |brief| brief.id.as_ref());
    each_names_another(groups.into_iter(), Field::Id, |also_in| {
        Problem::DuplicateBriefId { also_in }
    })
}

/// Each parsed brief whose frontmatter is valid, with what it parsed to.
fn valid(briefs: &[ParsedBrief]) -> impl Iterator<Item = (&ParsedBrief, &Brief)> {
    briefs.iter().filter_map(|p| Some((p, p.brief.as_ref()?)))
}

// A brief's node must exist, and must be the nearest node above its `briefs/` folder.
fn node_problems(briefs: &[ParsedBrief], nodes: &[ParsedNode]) -> Vec<Finding> {
    let nodes = NodeFolders::new(nodes);
    valid(briefs)
        .filter_map(|(parsed, brief)| {
            let node = brief.node.clone();
            let problem = match nodes.mismatch(&node, &briefs_folder(&parsed.file)?)? {
                NodeMismatch::NotFound => Problem::BriefNodeNotFound(node),
                NodeMismatch::WrongFolder => Problem::BriefInWrongFolder { node },
            };
            Some(parsed.field_finding(Field::Node, problem))
        })
        .collect()
}

fn missing_predecessors(briefs: &[ParsedBrief]) -> Vec<Finding> {
    let ids: BTreeSet<&BriefId> = briefs.iter().filter_map(|b| b.id.as_ref()).collect();
    valid(briefs)
        .filter_map(|(parsed, brief)| {
            let older = brief.supersedes.as_ref()?;
            (!ids.contains(older)).then(|| {
                let problem = Problem::SupersededBriefNotFound(older.clone());
                parsed.field_finding(Field::Supersedes, problem)
            })
        })
        .collect()
}

// A warning: the ID, not the folder, names a brief, so a mismatch only misleads a reader.
fn topic_mismatches(briefs: &[ParsedBrief]) -> Vec<Finding> {
    valid(briefs)
        .filter_map(|(parsed, brief)| {
            let folder = parsed.file.parent()?;
            let folder = folder.file_name();
            (folder != brief.topic.as_str()).then(|| {
                let problem = Problem::BriefTopicMismatch {
                    folder: folder.to_owned(),
                };
                parsed.field_finding(Field::Topic, problem)
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_br_and_seven_lowercase_hex_characters() {
        assert!(BriefId::parse("br-4c9e21a").is_some());
        for text in ["br-4c9e21", "br-4c9e21a0", "br-4C9E21A", "dc-4c9e21a", ""] {
            assert_eq!(BriefId::parse(text), None, "{text}");
        }
    }

    #[test]
    fn accepts_question_ids_from_d1_with_no_leading_zero() {
        for text in ["D1", "D9", "D10", "D123"] {
            assert!(QuestionId::parse(text).is_some(), "{text}");
        }
        for text in ["D0", "D01", "D", "d1", "D1a", "Q1", ""] {
            assert_eq!(QuestionId::parse(text), None, "{text}");
        }
    }

    #[test]
    fn accepts_one_lowercase_letter_as_an_option_id() {
        assert!(OptionId::parse('a').is_some());
        for letter in ['A', '1', 'é', '-'] {
            assert_eq!(OptionId::parse(letter), None, "{letter}");
        }
    }

    #[test]
    fn accepts_a_round_from_one() {
        assert_eq!(parse_round("2"), NonZeroU32::new(2));
        for text in ["0", "-1", "+1", "1.5", "two", ""] {
            assert_eq!(parse_round(text), None, "{text}");
        }
    }
}
