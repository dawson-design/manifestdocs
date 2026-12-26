//! Problems that `check` reports, and where it found them.

use std::fmt;

use crate::brief::{BriefId, OptionId, QuestionId};
use crate::id::NodeId;
use crate::paths::TreePath;
use crate::record::{DecisionId, RECORD_TOKENS, Topic};
use crate::refs::IssueRef;
use crate::tokens::grouped;

/// One problem in one file. `file` can name a folder, such as a skipped nested tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub file: TreePath,
    pub line: Option<u32>,
    pub problem: Problem,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

/// A frontmatter field of a node, a decision record or a brief.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Id,
    Title,
    Status,
    Summary,
    Repos,
    Work,
    SupersededBy,
    Node,
    Topic,
    DecidedBy,
    Date,
    Source,
    AppliesTo,
    Supersedes,
    Round,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// A Markdown file `check` reads whose bytes aren't UTF-8, so nothing in it is checked.
    NotUtf8,
    UnparsableFrontmatter(String),
    MissingField(Field),
    EmptyField(Field),
    UnquotedField(Field),
    WrongType {
        field: Field,
        expected: &'static str,
    },
    MalformedId(String),
    MalformedRepoRef(String),
    MalformedIssueRef(String),
    DuplicateId {
        also_in: TreePath,
    },
    UnknownStatus(String),
    SupersededWithoutReplacement,
    ReplacementWithoutSuperseded,
    SupersededBySelf,
    ReplacementNotFound(NodeId),
    NodeIdOutsideNodeFile(NodeId),
    /// A node ID in a file under a reserved folder named `folder`, such as `briefs`.
    NodeInReservedFolder {
        id: NodeId,
        folder: String,
    },
    BrokenLink(String),
    /// `path` is the link's path as written, and `anchor` the part after `#`.
    MissingAnchor {
        path: String,
        anchor: String,
    },
    NoRootNode {
        expected: TreePath,
    },
    NestedTreeSkipped,
    UnknownField(String),
    NodeFileWithoutId,
    /// A node with child nodes has a body estimated at `tokens`, over the tree's `node_tokens`.
    NodeTooLarge {
        tokens: u32,
        limit: u32,
    },
    MalformedDecisionId(String),
    DuplicateDecisionId {
        also_in: TreePath,
    },
    UnknownRecordStatus(String),
    RecordNodeNotFound(NodeId),
    /// The record's `node` isn't the node owning the `decisions/` folder it's in.
    RecordInWrongFolder {
        node: NodeId,
    },
    SupersededRecordNotFound(DecisionId),
    AcceptedTopicTwice {
        topic: Topic,
        also_in: TreePath,
    },
    /// A record's body is estimated at `tokens`, over the fixed `RECORD_TOKENS`.
    RecordTooLarge {
        tokens: u32,
    },
    /// An issue in a node's `work` that `gh` can't read: it doesn't exist, or its repo
    /// doesn't or can't be read.
    IssueNotFound(IssueRef),
    /// An issue whose `feature:` line names a node ID that isn't in the tree.
    IssueNamesUnknownNode {
        issue: IssueRef,
        id: NodeId,
    },
    /// An issue whose `feature:` line isn't followed by a node ID.
    MalformedFeatureLine {
        issue: IssueRef,
        value: String,
    },
    /// An issue linked to the node whose body shares `words` consecutive words with the
    /// node's body, at least `COPIED_WORDS`.
    IssueCopiesSpec {
        issue: IssueRef,
        words: usize,
    },
    MalformedBriefId(String),
    UnknownBriefStatus(String),
    /// A brief's body has no level-2 heading.
    NoQuestions,
    /// A level-2 heading in a brief that isn't `D<n>. <question>`.
    MalformedQuestionHeading,
    /// A level-3 heading in a question that isn't `<letter>. <label>`.
    MalformedOptionHeading,
    DuplicateQuestionId(QuestionId),
    DuplicateOptionId(OptionId),
    TooFewOptions,
    RecommendedTwice,
    /// A fact whose value isn't one the format lists for its key.
    UnknownFactValue {
        key: String,
        value: String,
    },
    QuestionWithoutRecommendation(QuestionId),
    /// A fact whose key the format doesn't list, warned about as an unknown field is.
    UnknownFact(String),
    DuplicateBriefId {
        also_in: TreePath,
    },
    BriefNodeNotFound(NodeId),
    /// The brief's `node` isn't the node owning the `briefs/` folder it's in.
    BriefInWrongFolder {
        node: NodeId,
    },
    SupersededBriefNotFound(BriefId),
    /// The brief's `topic` isn't the name of its folder, `folder`.
    BriefTopicMismatch {
        folder: String,
    },
}

impl Problem {
    pub fn severity(&self) -> Severity {
        match self {
            Self::NoRootNode { .. }
            | Self::NestedTreeSkipped
            | Self::UnknownField(_)
            | Self::NodeFileWithoutId
            | Self::NodeTooLarge { .. }
            | Self::RecordTooLarge { .. }
            | Self::IssueNamesUnknownNode { .. }
            | Self::MalformedFeatureLine { .. }
            | Self::IssueCopiesSpec { .. }
            | Self::QuestionWithoutRecommendation(_)
            | Self::UnknownFact(_)
            | Self::BriefTopicMismatch { .. } => Severity::Warning,
            Self::NotUtf8
            | Self::UnparsableFrontmatter(_)
            | Self::MissingField(_)
            | Self::EmptyField(_)
            | Self::UnquotedField(_)
            | Self::WrongType { .. }
            | Self::MalformedId(_)
            | Self::MalformedRepoRef(_)
            | Self::MalformedIssueRef(_)
            | Self::DuplicateId { .. }
            | Self::UnknownStatus(_)
            | Self::SupersededWithoutReplacement
            | Self::ReplacementWithoutSuperseded
            | Self::SupersededBySelf
            | Self::ReplacementNotFound(_)
            | Self::NodeIdOutsideNodeFile(_)
            | Self::NodeInReservedFolder { .. }
            | Self::BrokenLink(_)
            | Self::MissingAnchor { .. }
            | Self::MalformedDecisionId(_)
            | Self::DuplicateDecisionId { .. }
            | Self::UnknownRecordStatus(_)
            | Self::RecordNodeNotFound(_)
            | Self::RecordInWrongFolder { .. }
            | Self::SupersededRecordNotFound(_)
            | Self::AcceptedTopicTwice { .. }
            | Self::IssueNotFound(_)
            | Self::MalformedBriefId(_)
            | Self::UnknownBriefStatus(_)
            | Self::NoQuestions
            | Self::MalformedQuestionHeading
            | Self::MalformedOptionHeading
            | Self::DuplicateQuestionId(_)
            | Self::DuplicateOptionId(_)
            | Self::TooFewOptions
            | Self::RecommendedTwice
            | Self::UnknownFactValue { .. }
            | Self::DuplicateBriefId { .. }
            | Self::BriefNodeNotFound(_)
            | Self::BriefInWrongFolder { .. }
            | Self::SupersededBriefNotFound(_) => Severity::Error,
        }
    }

    /// The variant's name in snake case, which names the problem in JSON output.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotUtf8 => "not_utf8",
            Self::UnparsableFrontmatter(_) => "unparsable_frontmatter",
            Self::MissingField(_) => "missing_field",
            Self::EmptyField(_) => "empty_field",
            Self::UnquotedField(_) => "unquoted_field",
            Self::WrongType { .. } => "wrong_type",
            Self::MalformedId(_) => "malformed_id",
            Self::MalformedRepoRef(_) => "malformed_repo_ref",
            Self::MalformedIssueRef(_) => "malformed_issue_ref",
            Self::DuplicateId { .. } => "duplicate_id",
            Self::UnknownStatus(_) => "unknown_status",
            Self::SupersededWithoutReplacement => "superseded_without_replacement",
            Self::ReplacementWithoutSuperseded => "replacement_without_superseded",
            Self::SupersededBySelf => "superseded_by_self",
            Self::ReplacementNotFound(_) => "replacement_not_found",
            Self::NodeIdOutsideNodeFile(_) => "node_id_outside_node_file",
            Self::NodeInReservedFolder { .. } => "node_in_reserved_folder",
            Self::BrokenLink(_) => "broken_link",
            Self::MissingAnchor { .. } => "missing_anchor",
            Self::NoRootNode { .. } => "no_root_node",
            Self::NestedTreeSkipped => "nested_tree_skipped",
            Self::UnknownField(_) => "unknown_field",
            Self::NodeFileWithoutId => "node_file_without_id",
            Self::NodeTooLarge { .. } => "node_too_large",
            Self::MalformedDecisionId(_) => "malformed_decision_id",
            Self::DuplicateDecisionId { .. } => "duplicate_decision_id",
            Self::UnknownRecordStatus(_) => "unknown_record_status",
            Self::RecordNodeNotFound(_) => "record_node_not_found",
            Self::RecordInWrongFolder { .. } => "record_in_wrong_folder",
            Self::SupersededRecordNotFound(_) => "superseded_record_not_found",
            Self::AcceptedTopicTwice { .. } => "accepted_topic_twice",
            Self::RecordTooLarge { .. } => "record_too_large",
            Self::IssueNotFound(_) => "issue_not_found",
            Self::IssueNamesUnknownNode { .. } => "issue_names_unknown_node",
            Self::MalformedFeatureLine { .. } => "malformed_feature_line",
            Self::IssueCopiesSpec { .. } => "issue_copies_spec",
            Self::MalformedBriefId(_) => "malformed_brief_id",
            Self::UnknownBriefStatus(_) => "unknown_brief_status",
            Self::NoQuestions => "no_questions",
            Self::MalformedQuestionHeading => "malformed_question_heading",
            Self::MalformedOptionHeading => "malformed_option_heading",
            Self::DuplicateQuestionId(_) => "duplicate_question_id",
            Self::DuplicateOptionId(_) => "duplicate_option_id",
            Self::TooFewOptions => "too_few_options",
            Self::RecommendedTwice => "recommended_twice",
            Self::UnknownFactValue { .. } => "unknown_fact_value",
            Self::QuestionWithoutRecommendation(_) => "question_without_recommendation",
            Self::UnknownFact(_) => "unknown_fact",
            Self::DuplicateBriefId { .. } => "duplicate_brief_id",
            Self::BriefNodeNotFound(_) => "brief_node_not_found",
            Self::BriefInWrongFolder { .. } => "brief_in_wrong_folder",
            Self::SupersededBriefNotFound(_) => "superseded_brief_not_found",
            Self::BriefTopicMismatch { .. } => "brief_topic_mismatch",
        }
    }
}

impl Field {
    pub fn name(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::Title => "title",
            Self::Status => "status",
            Self::Summary => "summary",
            Self::Repos => "repos",
            Self::Work => "work",
            Self::SupersededBy => "superseded_by",
            Self::Node => "node",
            Self::Topic => "topic",
            Self::DecidedBy => "decided_by",
            Self::Date => "date",
            Self::Source => "source",
            Self::AppliesTo => "applies_to",
            Self::Supersedes => "supersedes",
            Self::Round => "round",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|field| field.name() == name)
    }

    /// The YAML type the field takes, as a problem message names it.
    pub fn expected(self) -> &'static str {
        match self {
            Self::Repos | Self::Work => "a list",
            Self::Id | Self::Title | Self::Status | Self::Summary | Self::SupersededBy => "text",
            Self::Source | Self::AppliesTo => "a list",
            Self::Node | Self::DecidedBy | Self::Supersedes => "text",
            Self::Topic => "kebab-case text",
            Self::Date => "a date, YYYY-MM-DD",
            Self::Round => "a whole number from 1",
        }
    }

    // Node fields only, so `from_name` still treats a node's `topic` as an unknown field.
    const ALL: [Field; 7] = [
        Self::Id,
        Self::Title,
        Self::Status,
        Self::Summary,
        Self::Repos,
        Self::Work,
        Self::SupersededBy,
    ];
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Error => "error",
            Self::Warning => "warning",
        })
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotUtf8 => {
                f.write_str("file isn't UTF-8 text, so it wasn't checked; save it as UTF-8")
            }
            Self::UnparsableFrontmatter(detail) => {
                write!(f, "frontmatter isn't valid YAML: {detail}")
            }
            Self::MissingField(field) => write!(f, "missing `{}`", field.name()),
            Self::EmptyField(field) => write!(f, "`{}` is empty", field.name()),
            Self::UnquotedField(field) => write!(f, "`{}` must be double-quoted", field.name()),
            Self::WrongType { field, expected } => {
                write!(f, "`{}` must be {expected}", field.name())
            }
            Self::MalformedId(text) => {
                write!(
                    f,
                    "malformed node ID `{text}`: expected `fd-` and 6 lowercase hex characters"
                )
            }
            Self::MalformedRepoRef(text) => {
                write!(f, "malformed repo `{text}`: expected `owner/name`")
            }
            Self::MalformedIssueRef(text) => write!(
                f,
                "malformed work item `{text}`: expected `owner/name#number`"
            ),
            Self::DuplicateId { also_in } => write!(f, "ID is also used by `{also_in}`"),
            Self::UnknownStatus(status) => write!(
                f,
                "status `{status}` isn't in `statuses` in manifestdocs.yaml"
            ),
            Self::SupersededWithoutReplacement => {
                f.write_str("status is `superseded` but `superseded_by` is missing")
            }
            Self::ReplacementWithoutSuperseded => {
                f.write_str("`superseded_by` is set but status isn't `superseded`")
            }
            Self::SupersededBySelf => f.write_str("`superseded_by` names this node"),
            Self::ReplacementNotFound(id) => write!(
                f,
                "`superseded_by` names `{id}`, which isn't a node in this tree"
            ),
            Self::NodeIdOutsideNodeFile(id) => {
                write!(
                    f,
                    "node ID `{id}` in a file that isn't named after its folder"
                )
            }
            Self::NodeInReservedFolder { id, folder } => write!(
                f,
                "node ID `{id}` under a `{folder}/` folder: a folder named `{folder}` is never a node, nor is any folder in it"
            ),
            Self::BrokenLink(target) => write!(f, "broken link `{target}`"),
            Self::MissingAnchor { path, anchor } => write!(f, "no heading `#{anchor}` in `{path}`"),
            Self::NoRootNode { expected } => write!(f, "no root node `{expected}`"),
            Self::NestedTreeSkipped => f.write_str("skipped nested tree"),
            Self::UnknownField(name) => write!(f, "unknown field `{name}`"),
            Self::NodeFileWithoutId => f.write_str("node file has frontmatter but no `id`"),
            Self::NodeTooLarge { tokens, limit } => write!(
                f,
                "node body is about {} tokens, over `node_tokens` ({}); move detail into child nodes or a linked supporting doc",
                grouped(*tokens),
                grouped(*limit)
            ),
            Self::MalformedDecisionId(text) => write!(
                f,
                "malformed decision ID `{text}`: expected `dc-` and 7 lowercase hex characters"
            ),
            Self::DuplicateDecisionId { also_in } => {
                write!(f, "decision ID is also used by `{also_in}`")
            }
            Self::UnknownRecordStatus(status) => write!(
                f,
                "status `{status}` isn't a record status: expected `proposed`, `accepted`, `superseded` or `rejected`"
            ),
            Self::RecordNodeNotFound(id) => {
                write!(f, "`node` names `{id}`, which isn't a node in this tree")
            }
            Self::RecordInWrongFolder { node } => write!(
                f,
                "`node` is `{node}`, but the record's `decisions/` folder isn't that node's"
            ),
            Self::SupersededRecordNotFound(id) => write!(
                f,
                "`supersedes` names `{id}`, which isn't a decision record in this tree"
            ),
            Self::AcceptedTopicTwice { topic, also_in } => write!(
                f,
                "another accepted record, `{also_in}`, has topic `{topic}`"
            ),
            Self::RecordTooLarge { tokens } => write!(
                f,
                "record body is about {} tokens, over {}; a choice that needs more is a spec change or an ADR",
                grouped(*tokens),
                grouped(RECORD_TOKENS)
            ),
            Self::IssueNotFound(issue) => write!(
                f,
                "`work` names `{issue}`, which isn't an issue you can read on GitHub"
            ),
            Self::IssueNamesUnknownNode { issue, id } => write!(
                f,
                "issue `{issue}` has `feature: {id}`, which isn't a node in this tree"
            ),
            Self::MalformedFeatureLine { issue, value } => write!(
                f,
                "issue `{issue}` has a malformed `feature:` line `{value}`: expected `fd-` and 6 lowercase hex characters"
            ),
            Self::IssueCopiesSpec { issue, words } => write!(
                f,
                "issue `{issue}` copies {words} words in a row from this node; link to the node instead"
            ),
            Self::MalformedBriefId(text) => write!(
                f,
                "malformed brief ID `{text}`: expected `br-` and 7 lowercase hex characters"
            ),
            Self::UnknownBriefStatus(status) => write!(
                f,
                "status `{status}` isn't a brief status: expected `open`, `decided`, `withdrawn` or `superseded`"
            ),
            Self::NoQuestions => {
                f.write_str("brief has no questions: each is a level-2 heading `## D1. <question>`")
            }
            Self::MalformedQuestionHeading => f.write_str(
                "a question's heading must be `## D<n>. <question>`, with n from 1",
            ),
            Self::MalformedOptionHeading => f.write_str(
                "an option's heading must be `### <letter>. <label>`, with an optional `(recommended)` at the end",
            ),
            Self::DuplicateQuestionId(id) => write!(f, "question `{id}` is already in this brief"),
            Self::DuplicateOptionId(id) => write!(f, "option `({id})` is already in this question"),
            Self::TooFewOptions => f.write_str("a question needs at least two options"),
            Self::RecommendedTwice => {
                f.write_str("another option in this question is already recommended")
            }
            Self::UnknownFactValue { key, value } => write!(
                f,
                "`{key}: {value}` isn't allowed: expected {}",
                fact_values(key)
            ),
            Self::QuestionWithoutRecommendation(id) => {
                write!(f, "question `{id}` has no **Recommendation.**")
            }
            Self::UnknownFact(key) => write!(f, "unknown fact `{key}`"),
            Self::DuplicateBriefId { also_in } => {
                write!(f, "brief ID is also used by `{also_in}`")
            }
            Self::BriefNodeNotFound(id) => {
                write!(f, "`node` names `{id}`, which isn't a node in this tree")
            }
            Self::BriefInWrongFolder { node } => write!(
                f,
                "`node` is `{node}`, but the brief's `briefs/` folder isn't that node's"
            ),
            Self::SupersededBriefNotFound(id) => write!(
                f,
                "`supersedes` names `{id}`, which isn't a brief in this tree"
            ),
            Self::BriefTopicMismatch { folder } => write!(
                f,
                "`topic` isn't `{folder}`, the name of the brief's folder"
            ),
        }
    }
}

/// The values a fact takes, as a problem message names them.
fn fact_values(key: &str) -> &'static str {
    match key {
        "Pick" => "`one` or `any`",
        "Evidence" => "`sketch`, `mockup`, `prototype`, `spike` or `measurement`",
        _ => "`yes` or `no`",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The codes are part of the JSON output's schema 1, so changing one raises the version.
    #[test]
    fn codes_are_the_variant_names_in_snake_case() {
        let id = || NodeId::parse("fd-000001").expect("a valid ID");
        let path = || TreePath::new("a.md").expect("a valid path");
        let text = || String::from("x");
        let decision = || DecisionId::parse("dc-0000001").expect("a valid decision ID");
        let issue = || IssueRef::parse("acme/docs#1").expect("a valid issue reference");
        let question = || QuestionId::parse("D1").expect("a valid question ID");
        let problems = [
            Problem::NotUtf8,
            Problem::UnparsableFrontmatter(text()),
            Problem::MissingField(Field::Id),
            Problem::EmptyField(Field::Title),
            Problem::UnquotedField(Field::Summary),
            Problem::WrongType {
                field: Field::Repos,
                expected: "a list",
            },
            Problem::MalformedId(text()),
            Problem::MalformedRepoRef(text()),
            Problem::MalformedIssueRef(text()),
            Problem::DuplicateId { also_in: path() },
            Problem::UnknownStatus(text()),
            Problem::SupersededWithoutReplacement,
            Problem::ReplacementWithoutSuperseded,
            Problem::SupersededBySelf,
            Problem::ReplacementNotFound(id()),
            Problem::NodeIdOutsideNodeFile(id()),
            Problem::NodeInReservedFolder {
                id: id(),
                folder: text(),
            },
            Problem::BrokenLink(text()),
            Problem::MissingAnchor {
                path: text(),
                anchor: text(),
            },
            Problem::NoRootNode { expected: path() },
            Problem::NestedTreeSkipped,
            Problem::UnknownField(text()),
            Problem::NodeFileWithoutId,
            Problem::NodeTooLarge {
                tokens: 2,
                limit: 1,
            },
            Problem::MalformedDecisionId(text()),
            Problem::DuplicateDecisionId { also_in: path() },
            Problem::UnknownRecordStatus(text()),
            Problem::RecordNodeNotFound(id()),
            Problem::RecordInWrongFolder { node: id() },
            Problem::SupersededRecordNotFound(decision()),
            Problem::AcceptedTopicTwice {
                topic: Topic::parse("page-size").expect("a valid topic"),
                also_in: path(),
            },
            Problem::RecordTooLarge { tokens: 301 },
            Problem::IssueNotFound(issue()),
            Problem::IssueNamesUnknownNode {
                issue: issue(),
                id: id(),
            },
            Problem::MalformedFeatureLine {
                issue: issue(),
                value: text(),
            },
            Problem::IssueCopiesSpec {
                issue: issue(),
                words: 50,
            },
            Problem::MalformedBriefId(text()),
            Problem::UnknownBriefStatus(text()),
            Problem::NoQuestions,
            Problem::MalformedQuestionHeading,
            Problem::MalformedOptionHeading,
            Problem::DuplicateQuestionId(question()),
            Problem::DuplicateOptionId(OptionId::parse('a').expect("a valid option ID")),
            Problem::TooFewOptions,
            Problem::RecommendedTwice,
            Problem::UnknownFactValue {
                key: text(),
                value: text(),
            },
            Problem::QuestionWithoutRecommendation(question()),
            Problem::UnknownFact(text()),
            Problem::DuplicateBriefId { also_in: path() },
            Problem::BriefNodeNotFound(id()),
            Problem::BriefInWrongFolder { node: id() },
            Problem::SupersededBriefNotFound(
                BriefId::parse("br-0000001").expect("a valid brief ID"),
            ),
            Problem::BriefTopicMismatch { folder: text() },
        ];

        let codes: Vec<&str> = problems.iter().map(Problem::code).collect();

        assert_eq!(
            codes,
            [
                "not_utf8",
                "unparsable_frontmatter",
                "missing_field",
                "empty_field",
                "unquoted_field",
                "wrong_type",
                "malformed_id",
                "malformed_repo_ref",
                "malformed_issue_ref",
                "duplicate_id",
                "unknown_status",
                "superseded_without_replacement",
                "replacement_without_superseded",
                "superseded_by_self",
                "replacement_not_found",
                "node_id_outside_node_file",
                "node_in_reserved_folder",
                "broken_link",
                "missing_anchor",
                "no_root_node",
                "nested_tree_skipped",
                "unknown_field",
                "node_file_without_id",
                "node_too_large",
                "malformed_decision_id",
                "duplicate_decision_id",
                "unknown_record_status",
                "record_node_not_found",
                "record_in_wrong_folder",
                "superseded_record_not_found",
                "accepted_topic_twice",
                "record_too_large",
                "issue_not_found",
                "issue_names_unknown_node",
                "malformed_feature_line",
                "issue_copies_spec",
                "malformed_brief_id",
                "unknown_brief_status",
                "no_questions",
                "malformed_question_heading",
                "malformed_option_heading",
                "duplicate_question_id",
                "duplicate_option_id",
                "too_few_options",
                "recommended_twice",
                "unknown_fact_value",
                "question_without_recommendation",
                "unknown_fact",
                "duplicate_brief_id",
                "brief_node_not_found",
                "brief_in_wrong_folder",
                "superseded_brief_not_found",
                "brief_topic_mismatch",
            ]
        );
    }
}
