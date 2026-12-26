//! `check` on decision briefs: each brief's frontmatter, questions, options and facts, and
//! node IDs under the reserved folders.

use std::fs;

use serde_json::Value;

use crate::support::{Fixture, Run, node};

const FILE: &str = "search/briefs/search-layout/brief.md";

/// Valid frontmatter for a brief on the Search node, with its fields on lines 2 to 9.
const HEAD: &str = "---\nid: br-4c9e21a\nnode: fd-000002\ntitle: \"Search results layout\"\ntopic: search-layout\nstatus: open\nround: 1\nsupersedes: null\ndate: 2026-11-09\n---\n";

/// A valid question, whose heading is the body's third line.
const QUESTION: &str = "\nIntro.\n\n## D1. How should results be laid out?\n\n- Blocks: The results component\n- Pick: one\n- Other: yes\n- Reversible: yes\n\n**Drivers.**\n- Photos readable at a glance\n\n**Recommendation.** (b), because the prototype held up.\n\n### a. Dense list\n- Evidence: mockup\n\n![List](list.svg)\n\n### b. Card grid (recommended)\n- Evidence: prototype\n\n[Prototype](grid-proto.html)\n";

/// Checks a tree with a root node, a Search node, the brief's media, and `brief` at `FILE`.
fn check_brief(name: &str, brief: &str) -> Run {
    check_briefs(name, &[(FILE, brief)])
}

/// Checks a tree with a root node, a Search node, the media `QUESTION` links to in each brief
/// folder, and `briefs` at their paths.
fn check_briefs(name: &str, briefs: &[(&str, &str)]) -> Run {
    let root = node("fd-000001", "Demo");
    let search = node("fd-000002", "Search");
    let mut files = vec![
        ("manifestdocs.yaml".to_owned(), "name: demo\n".to_owned()),
        ("demo.md".to_owned(), root),
        ("search/search.md".to_owned(), search),
    ];
    for (path, text) in briefs {
        let folder = path.trim_end_matches("brief.md");
        files.push((format!("{folder}list.svg"), "<svg/>".to_owned()));
        files.push((format!("{folder}grid-proto.html"), "<p>grid</p>".to_owned()));
        files.push(((*path).to_owned(), (*text).to_owned()));
    }
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    Fixture::new(name, &files).check("")
}

/// A brief with `HEAD`'s fields, changed by `changes`, and a valid question.
fn brief(changes: &[(&str, &str)]) -> String {
    let head = changes
        .iter()
        .fold(HEAD.to_owned(), |head, (from, to)| head.replace(from, to));
    format!("{head}{QUESTION}")
}

/// A brief with valid frontmatter and `body`.
fn with_body(body: &str) -> String {
    format!("{HEAD}{body}")
}

#[test]
fn passes_a_valid_brief() {
    let run = check_brief("briefs-valid", &with_body(QUESTION));

    assert_eq!(run.stdout, "2 nodes: no problems\n");
    assert_eq!(run.code, 0);
}

#[test]
fn passes_a_brief_that_leaves_out_its_optional_fields_and_facts() {
    let head = "---\nid: br-4c9e21a\nnode: fd-000002\ntitle: \"Search results layout\"\ntopic: search-layout\nstatus: decided\ndate: 2026-11-09\n---\n";
    let body = "## D1. Which engine?\n\n**Recommendation.** (a).\n\n### a. One\n\n### b. Two\n";

    let run = check_brief("briefs-minimal", &format!("{head}{body}"));

    assert_eq!(run.stdout, "2 nodes: no problems\n");
    assert_eq!(run.code, 0);
}

#[test]
fn reports_each_node_in_a_briefs_folder_on_its_id_line() {
    let root = node("fd-000001", "Demo");
    let briefs = node("fd-000002", "Briefs");
    let inbox = node("fd-000003", "Inbox");
    let fixture = Fixture::new(
        "briefs-node-in-folder",
        &[
            ("manifestdocs.yaml", "name: demo\n"),
            ("demo.md", &root),
            ("briefs/briefs.md", &briefs),
            ("briefs/inbox/inbox.md", &inbox),
        ],
    );

    let run = fixture.check("");
    let json = fixture.run("", &["check", "--json"]);

    let never = "a folder named `briefs` is never a node, nor is any folder in it";
    assert_eq!(
        run.stdout,
        format!(
            "briefs/briefs.md:2: error: node ID `fd-000002` under a `briefs/` folder: {never}\n\
             briefs/inbox/inbox.md:2: error: node ID `fd-000003` under a `briefs/` folder: {never}\n\
             \n1 node: 2 errors\n"
        )
    );
    assert_eq!(run.code, 1);
    let output: Value = serde_json::from_str(&json.stdout).expect("stdout is one JSON object");
    let findings = output["data"]["findings"].as_array().expect("a list");
    let codes: Vec<&Value> = findings.iter().map(|finding| &finding["code"]).collect();
    assert_eq!(
        codes,
        ["node_in_reserved_folder", "node_in_reserved_folder"]
    );
}

#[test]
fn reports_a_node_in_a_reserved_folder_whose_frontmatter_never_closes() {
    let root = node("fd-000001", "Demo");
    let unclosed = "---\ntitle: \"Briefs\"\nid: fd-0000aa\n\n# Briefs\n";
    let fixture = Fixture::new(
        "briefs-node-unclosed",
        &[
            ("manifestdocs.yaml", "name: demo\n"),
            ("demo.md", &root),
            ("briefs/briefs.md", unclosed),
        ],
    );

    let run = fixture.check("");

    assert_eq!(
        run.stdout,
        "briefs/briefs.md:3: error: node ID `fd-0000aa` under a `briefs/` folder: a folder named `briefs` is never a node, nor is any folder in it\n\
         \n1 node: 1 error\n"
    );
    assert_eq!(run.code, 1);
}

#[test]
fn reports_a_node_in_a_decisions_folder_as_in_a_reserved_folder() {
    let root = node("fd-000001", "Demo");
    let decisions = node("fd-000002", "Decisions");
    let fixture = Fixture::new(
        "briefs-node-in-records-folder",
        &[
            ("manifestdocs.yaml", "name: demo\n"),
            ("demo.md", &root),
            ("decisions/decisions.md", &decisions),
        ],
    );

    let run = fixture.check("");

    let problem = "decisions/decisions.md:2: error: node ID `fd-000002` under a `decisions/` folder: a folder named `decisions` is never a node, nor is any folder in it\n";
    assert!(run.stdout.contains(problem), "{}", run.stdout);
    assert_eq!(run.code, 1);
}

#[test]
fn allows_brief_and_decision_ids_in_reserved_folders() {
    let root = node("fd-000001", "Demo");
    let search = node("fd-000002", "Search");
    let record = "---\nid: dc-0000001\nnode: fd-000002\ntitle: \"Engine\"\nstatus: accepted\ntopic: engine\ndate: 2026-11-09\n---\n";
    let fixture = Fixture::new(
        "briefs-reserved-ids",
        &[
            ("manifestdocs.yaml", "name: demo\n"),
            ("demo.md", &root),
            ("search/search.md", &search),
            ("search/briefs/search-layout/list.svg", "<svg/>"),
            ("search/briefs/search-layout/grid-proto.html", "<p>grid</p>"),
            (FILE, &with_body(QUESTION)),
            ("search/decisions/decisions.md", record),
        ],
    );

    let run = fixture.check("");

    assert_eq!(run.stdout, "2 nodes: no problems\n");
    assert_eq!(run.code, 0);
}

#[test]
fn reports_each_brief_frontmatter_problem_at_its_line() {
    let cases = [
        (
            "briefs-unquoted-title",
            HEAD.replace("\"Search results layout\"", "Search results layout"),
            "4: error: `title` must be double-quoted",
        ),
        (
            "briefs-missing-topic",
            HEAD.replace("topic: search-layout\n", ""),
            "1: error: missing `topic`",
        ),
        (
            "briefs-malformed-id",
            HEAD.replace("br-4c9e21a", "br-12"),
            "2: error: malformed brief ID `br-12`: expected `br-` and 7 lowercase hex characters",
        ),
        (
            "briefs-decision-id",
            HEAD.replace("br-4c9e21a", "dc-4c9e21a"),
            "2: error: malformed brief ID `dc-4c9e21a`: expected `br-` and 7 lowercase hex characters",
        ),
        (
            "briefs-malformed-node",
            HEAD.replace("node: fd-000002", "node: fd-12"),
            "3: error: malformed node ID `fd-12`: expected `fd-` and 6 lowercase hex characters",
        ),
        (
            "briefs-topic-case",
            HEAD.replace("topic: search-layout", "topic: Search Layout"),
            "5: error: `topic` must be kebab-case text",
        ),
        (
            "briefs-unknown-status",
            HEAD.replace("status: open", "status: accepted"),
            "6: error: status `accepted` isn't a brief status: expected `open`, `decided`, `withdrawn` or `superseded`",
        ),
        (
            "briefs-round-zero",
            HEAD.replace("round: 1", "round: 0"),
            "7: error: `round` must be a whole number from 1",
        ),
        (
            "briefs-round-list",
            HEAD.replace("round: 1", "round: [1]"),
            "7: error: `round` must be a whole number from 1",
        ),
        (
            "briefs-malformed-supersedes",
            HEAD.replace("supersedes: null", "supersedes: 4c9e21a"),
            "8: error: malformed brief ID `4c9e21a`: expected `br-` and 7 lowercase hex characters",
        ),
        (
            "briefs-date-format",
            HEAD.replace("date: 2026-11-09", "date: 09/11/2026"),
            "9: error: `date` must be a date, YYYY-MM-DD",
        ),
        (
            "briefs-unclosed",
            "---\nid: br-4c9e21a\nnode: fd-000002\n\n".to_owned(),
            "1: error: frontmatter isn't valid YAML: no closing `---` line",
        ),
    ];
    for (name, head, problem) in cases {
        let run = check_brief(name, &format!("{head}{QUESTION}"));

        assert_eq!(
            run.stdout,
            format!("{FILE}:{problem}\n\n2 nodes: 1 error\n"),
            "{name}"
        );
        assert_eq!(run.code, 1, "{name}");
    }
}

#[test]
fn reports_each_question_problem_at_its_line() {
    let options = "### a. One\n\n### b. Two\n";
    let recommend = "**Recommendation.** (a).\n\n";
    let cases = [
        (
            "briefs-no-questions",
            "\nIntro only.\n".to_owned(),
            "11: error: brief has no questions: each is a level-2 heading `## D1. <question>`",
        ),
        (
            "briefs-malformed-question",
            format!("## Q1. Which engine?\n\n{recommend}{options}"),
            "11: error: a question's heading must be `## D<n>. <question>`, with n from 1",
        ),
        (
            "briefs-malformed-option",
            format!("## D1. Which engine?\n\n{recommend}{options}### C. Three\n"),
            "18: error: an option's heading must be `### <letter>. <label>`, with an optional `(recommended)` at the end",
        ),
        (
            "briefs-duplicate-question",
            format!("{}## D1. Again?\n\n{recommend}{options}", &QUESTION[1..]),
            "34: error: question `D1` is already in this brief",
        ),
        (
            "briefs-duplicate-option",
            format!("## D1. Which engine?\n\n{recommend}{options}### a. Three\n"),
            "18: error: option `(a)` is already in this question",
        ),
        (
            "briefs-one-option",
            format!("## D1. Which engine?\n\n{recommend}### a. One\n"),
            "11: error: a question needs at least two options",
        ),
        (
            "briefs-recommended-twice",
            format!(
                "## D1. Which engine?\n\n{recommend}### a. One (recommended)\n\n### b. Two (recommended)\n"
            ),
            "17: error: another option in this question is already recommended",
        ),
        (
            "briefs-pick-value",
            format!("## D1. Which engine?\n\n- Pick: some\n\n{recommend}{options}"),
            "13: error: `Pick: some` isn't allowed: expected `one` or `any`",
        ),
        (
            "briefs-reversible-value",
            format!("## D1. Which engine?\n\n- Reversible: maybe\n\n{recommend}{options}"),
            "13: error: `Reversible: maybe` isn't allowed: expected `yes` or `no`",
        ),
        (
            "briefs-evidence-value",
            format!(
                "## D1. Which engine?\n\n{recommend}### a. One\n- Evidence: render\n\n### b. Two\n"
            ),
            "16: error: `Evidence: render` isn't allowed: expected `sketch`, `mockup`, `prototype`, `spike` or `measurement`",
        ),
    ];
    for (name, body, problem) in cases {
        let run = check_brief(name, &with_body(&body));

        assert_eq!(
            run.stdout,
            format!("{FILE}:{problem}\n\n2 nodes: 1 error\n"),
            "{name}"
        );
        assert_eq!(run.code, 1, "{name}");
    }
}

#[test]
fn warns_about_unknown_fields_and_facts_and_a_missing_recommendation() {
    let head = HEAD.replace("date: 2026-11-09\n", "date: 2026-11-09\nowner: sam\n");
    let body = "## D1. Which engine?\n\n- Owner: sam\n\n### a. One\n- Cost: low\n\n### b. Two\n";

    let run = check_brief("briefs-warnings", &format!("{head}{body}"));

    assert_eq!(
        run.stdout,
        format!(
            "{FILE}:10: warning: unknown field `owner`\n\
             {FILE}:12: warning: question `D1` has no **Recommendation.**\n\
             {FILE}:14: warning: unknown fact `Owner`\n\
             {FILE}:17: warning: unknown fact `Cost`\n\
             \n2 nodes: 4 warnings\n"
        )
    );
    assert_eq!(run.code, 0);
}

#[test]
fn reads_fact_names_in_any_capitals_and_warns_about_the_unknown_ones_beside_them() {
    let body = "## D1. Which engine?\n\n- reversible: no\n- Pick: any\n- owner: sam\n\n**Recommendation.** (a).\n\n### a. One\n- evidence: spike\n- Cost: low\n\n### b. Two\n";

    let run = check_brief("briefs-fact-capitals", &with_body(body));

    assert_eq!(
        run.stdout,
        format!(
            "{FILE}:15: warning: unknown fact `owner`\n\
             {FILE}:21: warning: unknown fact `Cost`\n\
             \n2 nodes: 2 warnings\n"
        )
    );
    assert_eq!(run.code, 0);
}

#[test]
fn reports_a_value_a_lowercase_fact_doesnt_take() {
    let body = "## D1. Which engine?\n\n- reversible: maybe\n\n**Recommendation.** (a).\n\n### a. One\n\n### b. Two\n";

    let run = check_brief("briefs-lowercase-value", &with_body(body));

    assert_eq!(
        run.stdout,
        format!(
            "{FILE}:13: error: `reversible: maybe` isn't allowed: expected `yes` or `no`\n\
             \n2 nodes: 1 error\n"
        )
    );
    assert_eq!(run.code, 1);
}

#[test]
fn passes_a_list_of_lowercase_names_with_no_known_fact() {
    let body = "## D1. Which engine?\n\n- owner: sam\n- cost: low\n\n**Recommendation.** (a).\n\n### a. One\n\n### b. Two\n";

    let run = check_brief("briefs-lowercase-context", &with_body(body));

    assert_eq!(run.stdout, "2 nodes: no problems\n");
    assert_eq!(run.code, 0);
}

#[test]
fn passes_a_recommendation_in_the_block_after_its_lead() {
    let body = "## D1. Which engine?\n\n**Recommendation.**\n\n**(a)**, because it's fast.\n\n### a. One\n\n### b. Two\n\n## D2. Which host?\n\n**Recommendation.**\n\n- (b)\n\n### a. One\n\n### b. Two\n";

    let run = check_brief("briefs-recommendation-below", &with_body(body));

    assert_eq!(run.stdout, "2 nodes: no problems\n");
    assert_eq!(run.code, 0);
}

#[test]
fn warns_when_no_recommendation_follows_its_lead() {
    let body = "## D1. Which engine?\n\n**Recommendation.**\n\n**Drivers.**\n- Speed\n\n### a. One\n\n### b. Two\n\n## D2. Which host?\n\n**Recommendation.**\n\n### a. One\n\n### b. Two\n";

    let run = check_brief("briefs-recommendation-empty", &with_body(body));

    assert_eq!(
        run.stdout,
        format!(
            "{FILE}:11: warning: question `D1` has no **Recommendation.**\n\
             {FILE}:22: warning: question `D2` has no **Recommendation.**\n\
             \n2 nodes: 2 warnings\n"
        )
    );
    assert_eq!(run.code, 0);
}

#[test]
fn reports_body_problems_when_the_frontmatter_has_errors_too() {
    let head = HEAD.replace("status: open", "status: final");
    let body = "## D1. Which engine?\n\n**Recommendation.** (a).\n\n### a. One\n";

    let run = check_brief("briefs-both", &format!("{head}{body}"));

    assert_eq!(
        run.stdout,
        format!(
            "{FILE}:6: error: status `final` isn't a brief status: expected `open`, `decided`, `withdrawn` or `superseded`\n\
             {FILE}:11: error: a question needs at least two options\n\
             \n2 nodes: 2 errors\n"
        )
    );
}

#[test]
fn ignores_a_brief_file_without_frontmatter() {
    let run = check_brief("briefs-no-frontmatter", "# Notes\n\nNot a brief yet.\n");

    assert_eq!(run.stdout, "2 nodes: no problems\n");
    assert_eq!(run.code, 0);
}

#[test]
fn reports_a_brief_that_isnt_utf8_and_checks_the_other_briefs() {
    let root = node("fd-000001", "Demo");
    let search = node("fd-000002", "Search");
    let other = "search/briefs/filters/brief.md";
    let other_head = HEAD.replace("br-4c9e21a", "br-5d0f32b");
    let question = "## D1. Which engine?\n\n**Recommendation.** (a).\n\n### a. One\n\n### b. Two\n";
    let fixture = Fixture::new(
        "briefs-not-utf8",
        &[
            ("manifestdocs.yaml", "name: demo\n"),
            ("demo.md", &root),
            ("search/search.md", &search),
            (FILE, ""),
            (other, &format!("{other_head}{question}")),
        ],
    );
    let with_byte_order_mark = format!("\u{feff}{}", with_body(question));
    let utf16: Vec<u8> = with_byte_order_mark
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    fs::write(fixture.path(FILE), utf16).expect("write a fixture file");

    let run = fixture.check("");

    assert_eq!(
        run.stdout,
        format!(
            "{other}:5: warning: `topic` isn't `filters`, the name of the brief's folder\n\
             {FILE}: error: file isn't UTF-8 text, so it wasn't checked; save it as UTF-8\n\
             \n2 nodes: 1 error, 1 warning\n"
        )
    );
    assert_eq!(run.stderr, "");
    assert_eq!(run.code, 1);
}

#[test]
fn passes_briefs_that_their_nodes_own_and_a_round_that_supersedes_another() {
    let round_two = brief(&[
        ("br-4c9e21a", "br-5d0f32b"),
        ("round: 1", "round: 2"),
        ("supersedes: null", "supersedes: br-4c9e21a"),
        ("topic: search-layout", "topic: search-layout-2"),
    ]);
    let at_root = brief(&[
        ("br-4c9e21a", "br-0000001"),
        ("node: fd-000002", "node: fd-000001"),
        ("topic: search-layout", "topic: scope"),
    ]);
    // A briefs folder in a folder that isn't a node belongs to the nearest node above.
    let below = brief(&[
        ("br-4c9e21a", "br-0000002"),
        ("topic: search-layout", "topic: filters"),
    ]);

    let run = check_briefs(
        "briefs-across-valid",
        &[
            (FILE, &brief(&[])),
            ("search/briefs/search-layout-2/brief.md", &round_two),
            ("briefs/scope/brief.md", &at_root),
            ("search/ui/briefs/filters/brief.md", &below),
        ],
    );

    assert_eq!(run.stdout, "2 nodes: no problems\n");
    assert_eq!(run.code, 0);
}

#[test]
fn reports_a_brief_id_used_twice_on_each_brief() {
    let other = "search/briefs/filters/brief.md";
    let copy = brief(&[("topic: search-layout", "topic: filters")]);

    let run = check_briefs(
        "briefs-duplicate-id",
        &[(FILE, &brief(&[])), (other, &copy)],
    );

    assert_eq!(
        run.stdout,
        format!(
            "{other}:2: error: brief ID is also used by `{FILE}`\n\
             {FILE}:2: error: brief ID is also used by `{other}`\n\
             \n2 nodes: 2 errors\n"
        )
    );
    assert_eq!(run.code, 1);
}

#[test]
fn reports_each_problem_across_briefs_at_its_line() {
    let cases = [
        (
            "briefs-node-not-found",
            brief(&[("node: fd-000002", "node: fd-000009")]),
            "3: error: `node` names `fd-000009`, which isn't a node in this tree",
            "1 error",
        ),
        (
            "briefs-wrong-folder",
            brief(&[("node: fd-000002", "node: fd-000001")]),
            "3: error: `node` is `fd-000001`, but the brief's `briefs/` folder isn't that node's",
            "1 error",
        ),
        (
            "briefs-topic-mismatch",
            brief(&[("topic: search-layout", "topic: layout")]),
            "5: warning: `topic` isn't `search-layout`, the name of the brief's folder",
            "1 warning",
        ),
        (
            "briefs-missing-predecessor",
            brief(&[("supersedes: null", "supersedes: br-0000009")]),
            "8: error: `supersedes` names `br-0000009`, which isn't a brief in this tree",
            "1 error",
        ),
    ];
    for (name, text, problem, summary) in cases {
        let run = check_brief(name, &text);

        assert_eq!(
            run.stdout,
            format!("{FILE}:{problem}\n\n2 nodes: {summary}\n"),
            "{name}"
        );
    }
}
