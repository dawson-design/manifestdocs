//! The body of a decision brief: its intro, and each question with its facts, drivers,
//! context, recommendation and options. `brief.rs` reads the frontmatter and calls this.
//!
//! Questions and options are found by their top-level headings, read with `pulldown-cmark`,
//! so a heading inside a code block, a quote or a list doesn't count.

use std::ops::Range;

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

use crate::brief::{Choice, Evidence, OptionId, Pick, Question, QuestionId, parse_yes_no};
use crate::finding::Problem;
use crate::markdown::{line_index, line_starts, options};
use crate::node::NonEmptyString;

/// The facts a question can state.
const QUESTION_FACTS: &[&str] = &["Blocks", "Pick", "Other", "Reversible"];

/// The facts an option can state.
const OPTION_FACTS: &[&str] = &["Evidence"];

/// What a brief's body holds, and the problems found reading it.
pub(crate) struct Body {
    pub(crate) intro: String,
    pub(crate) questions: Vec<Question>,
    /// Each with the file line it's on.
    pub(crate) problems: Vec<(u32, Problem)>,
}

/// Reads `body`, whose first line is `first_line` of its file.
pub(crate) fn read_body(body: &str, first_line: u32) -> Body {
    let headings = headings(body);
    let first_question = headings.iter().position(|h| h.level == HeadingLevel::H2);
    let mut reader = BodyReader {
        body,
        line_starts: line_starts(body),
        first_line,
        problems: Vec::new(),
    };
    let (intro_end, questions) = match first_question {
        None => {
            reader.problems.push((first_line, Problem::NoQuestions));
            (body.len(), Vec::new())
        }
        Some(first) => {
            let headings = &headings[first..];
            (headings[0].range.start, reader.questions(headings))
        }
    };
    Body {
        intro: body[..intro_end].trim().to_owned(),
        questions,
        problems: reader.problems,
    }
}

/// A top-level level-2 or level-3 heading, with its text and where it is in the body.
struct Heading {
    level: HeadingLevel,
    text: String,
    range: Range<usize>,
}

/// A top-level block in part of the body.
enum Block {
    List {
        range: Range<usize>,
        items: Vec<Item>,
    },
    Paragraph {
        range: Range<usize>,
        lead: Option<Lead>,
    },
    Other {
        range: Range<usize>,
    },
}

struct Item {
    range: Range<usize>,
    /// The item holds a list of its own, so it isn't one line of text.
    nested: bool,
}

/// Bold text that opens a paragraph, such as `**Drivers.**`, and the offset it ends at.
struct Lead {
    text: String,
    end: usize,
}

/// One `Key: value` item in a facts list.
struct Fact {
    /// The known name that `key` matches in any capitals.
    name: Option<&'static str>,
    /// As the author wrote it.
    key: String,
    value: String,
    line: u32,
}

/// A question's facts, with the defaults for those it leaves out.
struct QuestionFacts {
    blocks: Option<String>,
    pick: Pick,
    other: bool,
    reversible: Option<bool>,
}

impl Block {
    fn range(&self) -> &Range<usize> {
        match self {
            Self::List { range, .. } | Self::Paragraph { range, .. } | Self::Other { range } => {
                range
            }
        }
    }

    /// The paragraph's lead, when this is a paragraph whose bold opening reads `name`, with or
    /// without a trailing `.` or `:`.
    fn lead_named(&self, name: &str) -> Option<&Lead> {
        let Self::Paragraph {
            lead: Some(lead), ..
        } = self
        else {
            return None;
        };
        (lead.text.trim().trim_end_matches(['.', ':']) == name).then_some(lead)
    }

    /// Whether this can be the recommendation when it follows a `**Recommendation.**` with no
    /// text: a list, or a paragraph that doesn't open another part of the question.
    fn can_recommend(&self) -> bool {
        match self {
            Self::List { .. } => true,
            Self::Paragraph { .. } => {
                self.lead_named("Drivers").is_none() && self.lead_named("Recommendation").is_none()
            }
            Self::Other { .. } => false,
        }
    }
}

/// Collects the parts of one body and the problems in it.
struct BodyReader<'a> {
    body: &'a str,
    line_starts: Vec<usize>,
    first_line: u32,
    problems: Vec<(u32, Problem)>,
}

impl BodyReader<'_> {
    fn line(&self, offset: usize) -> u32 {
        self.first_line + line_index(&self.line_starts, offset)
    }

    fn report(&mut self, line: u32, problem: Problem) {
        self.problems.push((line, problem));
    }

    /// The questions under `headings`, which start with the first level-2 heading.
    fn questions(&mut self, headings: &[Heading]) -> Vec<Question> {
        let mut questions: Vec<Question> = Vec::new();
        let starts = headings.iter().enumerate();
        let starts = starts.filter(|(_, heading)| heading.level == HeadingLevel::H2);
        for (index, heading) in starts {
            let rest = &headings[index + 1..];
            let option_count = rest.iter().take_while(|h| h.level == HeadingLevel::H3);
            let option_headings = &rest[..option_count.count()];
            let end = rest.get(option_headings.len());
            let end = end.map_or(self.body.len(), |next| next.range.start);
            let Some(question) = self.question(heading, option_headings, end) else {
                continue;
            };
            if questions.iter().any(|other| other.id == question.id) {
                self.report(question.line, Problem::DuplicateQuestionId(question.id));
                continue;
            }
            questions.push(question);
        }
        questions
    }

    fn question(&mut self, heading: &Heading, options: &[Heading], end: usize) -> Option<Question> {
        let line = self.line(heading.range.start);
        let Some((id, text)) = question_heading(&heading.text) else {
            self.report(line, Problem::MalformedQuestionHeading);
            return None;
        };
        let head = heading.range.end..options.first().map_or(end, |first| first.range.start);
        let blocks = self.blocks(head.clone());
        let mut skipped = Vec::new();
        let facts = self.leading_facts(&blocks, QUESTION_FACTS, &mut skipped);
        let facts = self.question_facts(facts);
        let drivers = self.drivers(&blocks, &mut skipped);
        let recommendation = self.recommendation(&blocks, &mut skipped);
        if recommendation.is_none() {
            self.report(line, Problem::QuestionWithoutRecommendation(id.clone()));
        }
        let context = self.rest(head, &mut skipped);
        let choices = self.choices(options, end, line);
        Some(Question {
            id,
            text,
            line,
            blocks: facts.blocks,
            pick: facts.pick,
            other: facts.other,
            reversible: facts.reversible,
            drivers,
            context,
            recommendation,
            options: choices,
        })
    }

    /// The options under `headings`, the last ending at `end`. `line` is the question's.
    fn choices(&mut self, headings: &[Heading], end: usize, line: u32) -> Vec<Choice> {
        let mut choices: Vec<Choice> = Vec::new();
        for (index, heading) in headings.iter().enumerate() {
            let next = headings.get(index + 1);
            let end = next.map_or(end, |next| next.range.start);
            let option_line = self.line(heading.range.start);
            let Some(choice) = self.choice(heading, end, option_line) else {
                continue;
            };
            if choices.iter().any(|other| other.id == choice.id) {
                self.report(option_line, Problem::DuplicateOptionId(choice.id));
                continue;
            }
            let recommended_before = choices.iter().any(|other| other.recommended);
            if choice.recommended && recommended_before {
                self.report(option_line, Problem::RecommendedTwice);
            }
            choices.push(choice);
        }
        if choices.len() < 2 {
            self.report(line, Problem::TooFewOptions);
        }
        choices
    }

    fn choice(&mut self, heading: &Heading, end: usize, line: u32) -> Option<Choice> {
        let Some((id, label, recommended)) = option_heading(&heading.text) else {
            self.report(line, Problem::MalformedOptionHeading);
            return None;
        };
        let range = heading.range.end..end;
        let blocks = self.blocks(range.clone());
        let mut skipped = Vec::new();
        let mut evidence = None;
        for fact in self.leading_facts(&blocks, OPTION_FACTS, &mut skipped) {
            match fact.name {
                Some("Evidence") => evidence = self.fact_value(&fact, Evidence::parse).or(evidence),
                _ => self.report(fact.line, Problem::UnknownFact(fact.key)),
            }
        }
        Some(Choice {
            id,
            label,
            recommended,
            evidence,
            detail: self.rest(range, &mut skipped),
        })
    }

    fn question_facts(&mut self, facts: Vec<Fact>) -> QuestionFacts {
        let mut read = QuestionFacts {
            blocks: None,
            pick: Pick::One,
            other: true,
            reversible: None,
        };
        for fact in facts {
            match fact.name {
                Some("Blocks") => read.blocks = Some(fact.value).filter(|value| !value.is_empty()),
                Some("Pick") => {
                    read.pick = self.fact_value(&fact, Pick::parse).unwrap_or(read.pick)
                }
                Some("Other") => {
                    read.other = self.fact_value(&fact, parse_yes_no).unwrap_or(read.other)
                }
                Some("Reversible") => {
                    read.reversible = self.fact_value(&fact, parse_yes_no).or(read.reversible);
                }
                _ => self.report(fact.line, Problem::UnknownFact(fact.key)),
            }
        }
        read
    }

    /// The fact's value parsed by `parse`, reporting a value it doesn't take.
    fn fact_value<T>(&mut self, fact: &Fact, parse: fn(&str) -> Option<T>) -> Option<T> {
        let parsed = parse(&fact.value);
        if parsed.is_none() {
            let problem = Problem::UnknownFactValue {
                key: fact.key.clone(),
                value: fact.value.clone(),
            };
            self.report(fact.line, problem);
        }
        parsed
    }

    /// The facts list that opens `blocks`: a list whose items are all one `Key: value` line,
    /// with at least one key in `known` or every key capitalized. Its range goes in `skipped`.
    fn leading_facts(
        &self,
        blocks: &[Block],
        known: &[&'static str],
        skipped: &mut Vec<Range<usize>>,
    ) -> Vec<Fact> {
        let Some(Block::List { range, items }) = blocks.first() else {
            return Vec::new();
        };
        let facts: Option<Vec<Fact>> = items.iter().map(|item| self.fact(item, known)).collect();
        let Some(facts) = facts else {
            return Vec::new();
        };
        let any_known = facts.iter().any(|fact| fact.name.is_some());
        let capitalized = |fact: &Fact| fact.key.starts_with(|c: char| c.is_ascii_uppercase());
        if !any_known && !facts.iter().all(capitalized) {
            return Vec::new();
        }
        skipped.push(range.clone());
        facts
    }

    fn fact(&self, item: &Item, known: &[&'static str]) -> Option<Fact> {
        if item.nested {
            return None;
        }
        let text = item_text(&self.body[item.range.clone()]);
        let (key, value) = text.split_once(':')?;
        let key = key.trim_end();
        let words = key.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ');
        let mut known = known.iter().copied();
        (!key.is_empty() && words).then(|| Fact {
            name: known.find(|name| name.eq_ignore_ascii_case(key)),
            key: key.to_owned(),
            value: value.trim().to_owned(),
            line: self.line(item.range.start),
        })
    }

    /// The list after a `**Drivers.**` paragraph. Both ranges go in `skipped`.
    fn drivers(&self, blocks: &[Block], skipped: &mut Vec<Range<usize>>) -> Vec<String> {
        let pairs = blocks.iter().zip(blocks.iter().skip(1));
        let mut lists = pairs.filter(|(lead, _)| lead.lead_named("Drivers").is_some());
        let Some((lead, Block::List { range, items })) = lists.next() else {
            return Vec::new();
        };
        skipped.push(lead.range().clone());
        skipped.push(range.clone());
        let texts = items
            .iter()
            .map(|item| item_text(&self.body[item.range.clone()]));
        texts.filter(|text| !text.is_empty()).collect()
    }

    /// The text after `**Recommendation.**` in the first paragraph that opens with it, or the
    /// block after that paragraph when it holds no more text. The ranges read go in `skipped`.
    fn recommendation(&self, blocks: &[Block], skipped: &mut Vec<Range<usize>>) -> Option<String> {
        let (index, lead) = blocks.iter().enumerate().find_map(|(index, block)| {
            let lead = block.lead_named("Recommendation")?;
            Some((index, lead))
        })?;
        let range = blocks[index].range();
        skipped.push(range.clone());
        let text = self.body[lead.end..range.end].trim_start_matches(['.', ':']);
        let text = text.trim();
        if !text.is_empty() {
            return Some(text.to_owned());
        }
        let next = blocks.get(index + 1).filter(|next| next.can_recommend())?;
        skipped.push(next.range().clone());
        Some(self.block_text(next).to_owned())
    }

    /// The block's Markdown. A list keeps its first item's indent, so its items stay siblings.
    fn block_text(&self, block: &Block) -> &str {
        let range = block.range();
        match block {
            Block::List { .. } => {
                let line_start = self.body[..range.start].rfind('\n').map_or(0, |at| at + 1);
                self.body[line_start..range.end].trim_end()
            }
            Block::Paragraph { .. } | Block::Other { .. } => self.body[range.clone()].trim(),
        }
    }

    /// The Markdown in `range` outside the `skipped` ranges, with a blank line between parts.
    fn rest(&self, range: Range<usize>, skipped: &mut [Range<usize>]) -> String {
        skipped.sort_by_key(|skip| skip.start);
        let mut parts = Vec::new();
        let mut from = range.start;
        for skip in skipped.iter() {
            parts.push(&self.body[from..skip.start]);
            from = skip.end;
        }
        parts.push(&self.body[from..range.end]);
        let parts = parts.into_iter().map(str::trim);
        let parts: Vec<&str> = parts.filter(|part| !part.is_empty()).collect();
        parts.join("\n\n")
    }

    /// The top-level blocks in `range`, with offsets into the whole body.
    fn blocks(&self, range: Range<usize>) -> Vec<Block> {
        let text = &self.body[range.clone()];
        let shift = |at: Range<usize>| at.start + range.start..at.end + range.start;
        let mut blocks = Vec::new();
        let mut depth = 0usize;
        let mut lead: Option<String> = None;
        let mut paragraph_opened = false;
        for (event, at) in Parser::new_ext(text, options()).into_offset_iter() {
            let at = shift(at);
            let opening = std::mem::take(&mut paragraph_opened);
            match event {
                Event::Start(tag) => {
                    paragraph_opened = depth == 0 && tag == Tag::Paragraph;
                    let opens_lead = depth == 1 && opening && tag == Tag::Strong;
                    if opens_lead {
                        lead = Some(String::new());
                    }
                    add_block(&mut blocks, depth, &tag, at);
                    depth += 1;
                }
                Event::End(end) => {
                    depth -= 1;
                    if depth == 1 && end == TagEnd::Strong {
                        set_lead(&mut blocks, lead.take(), at.end);
                    }
                }
                Event::Text(text) | Event::Code(text) => {
                    lead.iter_mut().for_each(|lead| lead.push_str(&text));
                }
                Event::Rule if depth == 0 => blocks.push(Block::Other { range: at }),
                _ => {}
            }
        }
        blocks
    }
}

/// Adds what a start tag at `depth` opens: a top-level block, a list item, or a list inside
/// an item.
fn add_block(blocks: &mut Vec<Block>, depth: usize, tag: &Tag, at: Range<usize>) {
    match (depth, tag, blocks.last_mut()) {
        (0, Tag::List(_), _) => blocks.push(Block::List {
            range: at,
            items: Vec::new(),
        }),
        (0, Tag::Paragraph, _) => blocks.push(Block::Paragraph {
            range: at,
            lead: None,
        }),
        (0, _, _) => blocks.push(Block::Other { range: at }),
        (1, Tag::Item, Some(Block::List { items, .. })) => items.push(Item {
            range: at,
            nested: false,
        }),
        (_, Tag::List(_), Some(Block::List { items, .. })) => {
            items
                .iter_mut()
                .last()
                .into_iter()
                .for_each(|item| item.nested = true);
        }
        _ => {}
    }
}

fn set_lead(blocks: &mut [Block], text: Option<String>, end: usize) {
    let (Some(text), Some(Block::Paragraph { lead, .. })) = (text, blocks.last_mut()) else {
        return;
    };
    *lead = Some(Lead { text, end });
}

/// The top-level level-2 and level-3 headings in `body`, in order.
fn headings(body: &str) -> Vec<Heading> {
    let mut headings = Vec::new();
    let mut depth = 0usize;
    let mut current: Option<Heading> = None;
    for (event, range) in Parser::new_ext(body, options()).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level, .. }) if depth == 0 => {
                let counted = matches!(level, HeadingLevel::H2 | HeadingLevel::H3);
                current = counted.then(|| Heading {
                    level,
                    text: String::new(),
                    range,
                });
                depth += 1;
            }
            Event::Start(_) => depth += 1,
            Event::End(end) => {
                depth -= 1;
                if matches!(end, TagEnd::Heading(_)) && depth == 0 {
                    headings.extend(current.take());
                }
            }
            Event::Text(text) | Event::Code(text) => {
                current.iter_mut().for_each(|h| h.text.push_str(&text));
            }
            _ => {}
        }
    }
    headings
}

/// `D1. How should results be laid out?` as its ID and question.
fn question_heading(text: &str) -> Option<(QuestionId, NonEmptyString)> {
    let (id, question) = text.trim().split_once(". ")?;
    Some((
        QuestionId::parse(id)?,
        NonEmptyString::new(question.trim().to_owned())?,
    ))
}

/// `b. Card grid (recommended)` as its ID, label, and whether it's recommended.
fn option_heading(text: &str) -> Option<(OptionId, NonEmptyString, bool)> {
    let (letter, label) = text.trim().split_once(". ")?;
    let mut letters = letter.chars();
    let (Some(letter), None) = (letters.next(), letters.next()) else {
        return None;
    };
    let label = label.trim();
    let (label, recommended) = match label.strip_suffix("(recommended)") {
        Some(label) => (label.trim_end(), true),
        None => (label, false),
    };
    let label = NonEmptyString::new(label.to_owned())?;
    Some((OptionId::parse(letter)?, label, recommended))
}

/// A list item's text without its marker, on one line.
fn item_text(source: &str) -> String {
    let source = source.trim_start();
    let unnumbered = source.trim_start_matches(|c: char| c.is_ascii_digit());
    let unmarked = unnumbered.strip_prefix(['-', '*', '+', '.', ')']);
    let words = unmarked.unwrap_or(unnumbered).split_whitespace();
    words.collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: &str = "\nIntro, with a [link](../../ranking.md).\n\n### Not an option\n\n## D1. How should results be laid out?\n\n- Blocks: The results component\n- Pick: any\n- Other: no\n- Reversible: yes\n\n**Drivers.**\n- Photos readable at a glance\n- Works at phone width\n\nContext: the current page.\n![Current](current.png)\n\n**Recommendation.** (b), because it meets both drivers.\n\n### a. Dense list\n- Evidence: mockup\n\nFits more results.\n![List](list.svg)\n\n### b. Card grid (recommended)\n- Evidence: prototype\n\n![Grid](grid.png)\n\n```markdown\n## D9. Not a question\n```\n";

    #[test]
    fn reads_a_question_with_its_facts_drivers_context_and_options() {
        let body = read_body(BODY, 9);

        assert!(body.problems.is_empty(), "{:?}", body.problems);
        assert_eq!(
            body.intro,
            "Intro, with a [link](../../ranking.md).\n\n### Not an option"
        );
        let [question] = body.questions.as_slice() else {
            panic!("one question: {:?}", body.questions);
        };
        assert_eq!(question.id.as_str(), "D1");
        assert_eq!(question.text.as_str(), "How should results be laid out?");
        assert_eq!(question.line, 14);
        assert_eq!(question.blocks.as_deref(), Some("The results component"));
        assert_eq!(question.pick, Pick::Any);
        assert!(!question.other);
        assert_eq!(question.reversible, Some(true));
        assert_eq!(
            question.drivers,
            ["Photos readable at a glance", "Works at phone width"]
        );
        assert_eq!(
            question.context,
            "Context: the current page.\n![Current](current.png)"
        );
        assert_eq!(
            question.recommendation.as_deref(),
            Some("(b), because it meets both drivers.")
        );
        let options: Vec<(char, &str, bool, Option<Evidence>, &str)> = question
            .options
            .iter()
            .map(|option| {
                (
                    option.id.as_char(),
                    option.label.as_str(),
                    option.recommended,
                    option.evidence,
                    option.detail.as_str(),
                )
            })
            .collect();
        assert_eq!(
            options,
            [
                (
                    'a',
                    "Dense list",
                    false,
                    Some(Evidence::Mockup),
                    "Fits more results.\n![List](list.svg)"
                ),
                (
                    'b',
                    "Card grid",
                    true,
                    Some(Evidence::Prototype),
                    "![Grid](grid.png)\n\n```markdown\n## D9. Not a question\n```"
                ),
            ]
        );
    }

    #[test]
    fn uses_the_defaults_for_facts_a_question_leaves_out() {
        let body = read_body(
            "## D1. Which engine?\n\n**Recommendation.** (a).\n\n### a. One\n\n### b. Two\n",
            1,
        );

        let question = &body.questions[0];
        assert!(body.problems.is_empty(), "{:?}", body.problems);
        assert_eq!(
            (question.blocks.as_deref(), question.pick, question.other),
            (None, Pick::One, true)
        );
        assert_eq!(question.reversible, None);
        assert!(question.drivers.is_empty());
        assert_eq!(question.context, "");
    }

    #[test]
    fn reads_a_list_that_isnt_all_facts_as_context() {
        let body = read_body(
            "## D1. Which engine?\n\n- Blocks: search\n- see the [spike](spike.md)\n\n**Recommendation.** (a).\n\n### a. One\n- Evidence: spike\n  - nested\n\n### b. Two\n",
            1,
        );

        let question = &body.questions[0];
        assert!(body.problems.is_empty(), "{:?}", body.problems);
        assert_eq!(question.blocks, None);
        assert_eq!(
            question.context,
            "- Blocks: search\n- see the [spike](spike.md)"
        );
        assert_eq!(question.options[0].evidence, None);
        assert_eq!(question.options[0].detail, "- Evidence: spike\n  - nested");
    }

    /// A question that opens with `head`, with a recommendation and two options.
    fn question_after(head: &str) -> Body {
        read_body(
            &format!(
                "## D1. Which engine?\n\n{head}\n\n**Recommendation.** (a).\n\n### a. One\n\n### b. Two\n"
            ),
            1,
        )
    }

    #[test]
    fn reads_known_fact_names_in_any_capitals() {
        let body = question_after("- reversible: no\n- Pick: any");

        let question = &body.questions[0];
        assert!(body.problems.is_empty(), "{:?}", body.problems);
        assert_eq!(
            (question.reversible, question.pick),
            (Some(false), Pick::Any)
        );
        assert_eq!(question.context, "");

        let body = question_after("- BLOCKS: search\n- pick: any\n- oTHER: no\n- REVERSIBLE: no");

        let question = &body.questions[0];
        assert!(body.problems.is_empty(), "{:?}", body.problems);
        assert_eq!(question.blocks.as_deref(), Some("search"));
        assert_eq!(
            (question.pick, question.other, question.reversible),
            (Pick::Any, false, Some(false))
        );
        assert_eq!(question.context, "");
    }

    #[test]
    fn reads_an_options_evidence_in_any_capitals() {
        let body = read_body(
            "## D1. Which engine?\n\n**Recommendation.** (a).\n\n### a. One\n- evidence: spike\n- cost: low\n\nFast.\n\n### b. Two\n- EVIDENCE: mockup\n",
            1,
        );

        let [one, two] = body.questions[0].options.as_slice() else {
            panic!("two options: {:?}", body.questions);
        };
        assert_eq!(body.problems, [(7, Problem::UnknownFact("cost".into()))]);
        assert_eq!(one.evidence, Some(Evidence::Spike));
        assert_eq!(one.detail, "Fast.");
        assert_eq!(two.evidence, Some(Evidence::Mockup));
        assert_eq!(two.detail, "");
    }

    #[test]
    fn reports_the_other_names_in_a_list_with_a_known_fact() {
        let body = question_after("- owner: sam\n- reversible: no\n- Cost: low\n- evidence: spike");

        let question = &body.questions[0];
        assert_eq!(
            body.problems,
            [
                (3, Problem::UnknownFact("owner".into())),
                (5, Problem::UnknownFact("Cost".into())),
                (6, Problem::UnknownFact("evidence".into())),
            ]
        );
        assert_eq!(question.reversible, Some(false));
        assert_eq!(question.context, "");
    }

    #[test]
    fn reads_a_list_with_no_known_fact_as_facts_only_when_every_name_is_capitalized() {
        let body = question_after("- Owner: sam\n- Cost: low");

        assert_eq!(
            body.problems,
            [
                (3, Problem::UnknownFact("Owner".into())),
                (4, Problem::UnknownFact("Cost".into())),
            ]
        );
        assert_eq!(body.questions[0].context, "");

        for list in [
            "- Owner: sam\n- cost: low",
            "- evidence: spike",
            "- https://example.com",
        ] {
            let body = question_after(list);

            assert!(body.problems.is_empty(), "{list}: {:?}", body.problems);
            assert_eq!(body.questions[0].context, list);
        }
    }

    #[test]
    fn reads_a_list_with_a_known_fact_and_other_text_as_context() {
        for list in [
            "- reversible: no\n- see the [spike](spike.md)",
            "- reversible: no\n- : no name",
            "- reversible: no\n  - nested",
        ] {
            let body = question_after(list);

            let question = &body.questions[0];
            assert!(body.problems.is_empty(), "{list}: {:?}", body.problems);
            assert_eq!(question.reversible, None, "{list}");
            assert_eq!(question.context, list);
        }
    }

    /// The problems, recommendation and context of a question that holds `text`.
    fn recommendation_in(text: &str) -> (Vec<(u32, Problem)>, Option<String>, String) {
        let body = read_body(
            &format!("## D1. Which engine?\n\n{text}\n\n### a. One\n\n### b. Two\n"),
            1,
        );
        let question = body.questions.into_iter().next().expect("one question");
        (body.problems, question.recommendation, question.context)
    }

    #[test]
    fn reads_the_block_after_a_recommendation_lead_alone_on_its_line() {
        let cases = [
            ("(b), because it's fast.", "(b), because it's fast."),
            (
                "**(b)**, because it's\nfast.",
                "**(b)**, because it's\nfast.",
            ),
            ("- (b)\n- It's fast.", "- (b)\n- It's fast."),
            ("1. (b)\n\n2. It's fast.", "1. (b)\n\n2. It's fast."),
        ];
        for (next, recommendation) in cases {
            let read = recommendation_in(&format!(
                "Before.\n\n**Recommendation.**\n\n{next}\n\nAfter.\n\nLast."
            ));

            assert_eq!(
                read,
                (
                    Vec::new(),
                    Some(recommendation.to_owned()),
                    "Before.\n\nAfter.\n\nLast.".to_owned()
                )
            );
        }
    }

    #[test]
    fn keeps_the_items_of_an_indented_recommendation_list_siblings() {
        let list = "  - (b)\n  - fast\n    - on a phone";

        let (problems, recommendation, context) =
            recommendation_in(&format!("**Recommendation.**\n\n{list}\n\nAfter."));

        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(recommendation.as_deref(), Some(list));
        assert_eq!(context, "After.");
    }

    #[test]
    fn reads_punctuation_after_a_bold_recommendation_as_part_of_the_lead() {
        for text in [
            "**Recommendation**: (b), fast.",
            "**Recommendation**. (b), fast.",
            "**Recommendation**:\n\n(b), fast.",
            "**Recommendation**.\n\n  (b), fast.",
        ] {
            let read = recommendation_in(text);

            let expected = (Vec::new(), Some("(b), fast.".to_owned()), String::new());
            assert_eq!(read, expected, "{text}");
        }

        let (problems, recommendation, _) = recommendation_in("**Recommendation**:");

        let id = QuestionId::parse("D1").expect("a question ID");
        assert_eq!(problems, [(1, Problem::QuestionWithoutRecommendation(id))]);
        assert_eq!(recommendation, None);
    }

    #[test]
    fn keeps_the_block_after_an_inline_recommendation_as_context() {
        let read = recommendation_in("**Recommendation.** (b).\n\nAfter.");

        assert_eq!(
            read,
            (Vec::new(), Some("(b).".to_owned()), "After.".to_owned())
        );
    }

    #[test]
    fn finds_no_recommendation_when_no_paragraph_or_list_follows_the_lead() {
        let cases = [
            ("", ""),
            ("**Recommendation.** (b).", "**Recommendation.** (b)."),
            ("**Drivers.** Speed.", "**Drivers.** Speed."),
            ("> (b).", "> (b)."),
            ("```text\n(b).\n```", "```text\n(b).\n```"),
            ("#### (b)\n\nFast.", "#### (b)\n\nFast."),
            ("---\n\n(b).", "---\n\n(b)."),
        ];
        for (next, context) in cases {
            let read = recommendation_in(&format!("**Recommendation.**\n\n{next}"));

            let id = QuestionId::parse("D1").expect("a question ID");
            let problems = vec![(1, Problem::QuestionWithoutRecommendation(id))];
            assert_eq!(read, (problems, None, context.to_owned()));
        }
    }

    #[test]
    fn reads_the_drivers_after_a_recommendation_lead_with_no_text() {
        let body = read_body(
            "## D1. Which engine?\n\n**Recommendation.**\n\n**Drivers.**\n- Speed\n\n### a. One\n\n### b. Two\n",
            1,
        );

        let question = &body.questions[0];
        assert_eq!(question.recommendation, None);
        assert_eq!(question.drivers, ["Speed"]);
        assert_eq!(question.context, "");
    }

    #[test]
    fn reads_option_headings() {
        let read = |text| {
            option_heading(text).map(|(id, label, recommended)| {
                (id.as_char(), label.as_str().to_owned(), recommended)
            })
        };

        assert_eq!(
            read("a. Dense list"),
            Some(('a', "Dense list".into(), false))
        );
        assert_eq!(
            read("b. Card grid (recommended)"),
            Some(('b', "Card grid".into(), true))
        );
        for text in [
            "A. Upper",
            "ab. Two letters",
            "a Dense",
            "a.",
            "a. (recommended)",
        ] {
            assert_eq!(read(text), None, "{text}");
        }
    }

    #[test]
    fn strips_list_markers_from_item_text() {
        assert_eq!(item_text("- Pick: one\n"), "Pick: one");
        assert_eq!(item_text("1. First\n   second line"), "First second line");
        assert_eq!(item_text("* Star"), "Star");
    }
}
