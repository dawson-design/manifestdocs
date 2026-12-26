use crate::support::{Fixture, node};

const CONFIG: (&str, &str) = ("manifestdocs.yaml", "name: demo\n");

#[test]
fn passes_a_tree_with_a_root_node_and_features() {
    let root = node("fd-000001", "Demo");
    let recipes = node("fd-000002", "Recipes");
    let fixture = Fixture::new(
        "clean",
        &[
            CONFIG,
            ("demo.md", &root),
            ("recipes/recipes.md", &recipes),
            ("recipes/notes.md", "# Notes\n"),
        ],
    );

    let run = fixture.check("");

    assert_eq!(run.stdout, "2 nodes: no problems\n");
    assert_eq!(run.code, 0);
}

#[test]
fn warns_when_the_root_node_is_missing() {
    let recipes = node("fd-000002", "Recipes");
    let fixture = Fixture::new("no-root", &[CONFIG, ("recipes/recipes.md", &recipes)]);

    let run = fixture.check("");

    assert_eq!(
        run.stdout,
        "manifestdocs.yaml: warning: no root node `demo.md`\n\n1 node: 1 warning\n"
    );
    assert_eq!(run.code, 0);
}

#[test]
fn skips_a_nested_tree_with_a_warning() {
    let root = node("fd-000001", "Demo");
    let vendor = node("fd-000003", "Vendor");
    let parts = node("fd-000004", "Parts");
    let fixture = Fixture::new(
        "nested",
        &[
            CONFIG,
            ("demo.md", &root),
            ("vendor/manifestdocs.yaml", "name: vendor\n"),
            ("vendor/vendor.md", &vendor),
            ("vendor/parts/parts.md", &parts),
        ],
    );

    let run = fixture.check("");

    assert_eq!(
        run.stdout,
        "vendor/: warning: skipped nested tree\n\n1 node: 1 warning\n"
    );
    assert_eq!(run.code, 0);
}

#[test]
fn never_treats_a_decisions_folder_as_a_node() {
    let root = node("fd-000001", "Demo");
    let decisions = "---\nid: dc-0000001\nnode: fd-000001\ntitle: \"Decisions\"\nstatus: accepted\ntopic: decisions\ndate: 2026-10-28\n---\n";
    let fixture = Fixture::new(
        "decisions",
        &[
            CONFIG,
            ("demo.md", &root),
            ("decisions/decisions.md", decisions),
        ],
    );

    let run = fixture.check("");

    assert_eq!(run.stdout, "1 node: no problems\n");
    assert_eq!(run.code, 0);
}

#[test]
fn finds_the_tree_from_a_subfolder_and_names_paths_from_there() {
    let recipes = node("fd-000002", "Recipes");
    let fixture = Fixture::new("subfolder", &[CONFIG, ("recipes/recipes.md", &recipes)]);

    let run = fixture.check("recipes");

    assert_eq!(
        run.stdout,
        "../manifestdocs.yaml: warning: no root node `demo.md`\n\n1 node: 1 warning\n"
    );
    assert_eq!(run.code, 0);
}

#[test]
fn fails_when_no_tree_is_found() {
    let fixture = Fixture::new("no-tree", &[("README.md", "# Readme\n")]);

    let run = fixture.check("");

    assert_eq!(
        run.stderr,
        "error: no manifestdocs.yaml in this folder or any folder above it, up to the repo root, and no .manifestdocs/config.yaml at or above it\n"
    );
    assert_eq!(run.stdout, "");
    assert_eq!(run.code, 2);
}

#[test]
fn stops_looking_for_the_tree_at_the_repo_root() {
    let fixture = Fixture::new(
        "repo-boundary",
        &[
            CONFIG,
            ("inner/.git/HEAD", "ref: refs/heads/main\n"),
            ("inner/notes.md", "# Notes\n"),
        ],
    );

    let run = fixture.check("inner");

    assert!(
        run.stderr.starts_with("error: no manifestdocs.yaml"),
        "{}",
        run.stderr
    );
    assert_eq!(run.code, 2);
}

#[test]
fn fails_on_an_invalid_config_with_its_line() {
    let fixture = Fixture::new(
        "bad-config",
        &[("manifestdocs.yaml", "name: demo\nstatues: [draft]\n")],
    );

    let run = fixture.check("");

    assert_eq!(
        run.stderr,
        "error: manifestdocs.yaml:2: unknown field `statues`, expected one of name, github, changes, statuses, node_tokens\n"
    );
    assert_eq!(run.stdout, "");
    assert_eq!(run.code, 2);
}

#[test]
fn accepts_a_status_the_config_lists_beside_superseded() {
    let root = node("fd-000001", "Demo").replace("status: draft", "status: live");
    let fixture = Fixture::new(
        "custom-statuses",
        &[
            (
                "manifestdocs.yaml",
                "name: demo\nstatuses: [live, Superseded]\n",
            ),
            ("demo.md", &root),
        ],
    );

    let run = fixture.check("");

    assert_eq!(run.stdout, "1 node: no problems\n", "{}", run.stderr);
    assert_eq!(run.code, 0);
}

#[test]
fn fails_on_config_values_it_cant_use() {
    let cases = [
        (
            "statuses-empty",
            "name: demo\nstatuses: []\n",
            "error: manifestdocs.yaml:2: `statuses` must list at least one status besides `superseded`\n",
        ),
        (
            "statuses-only-superseded",
            "name: demo\nstatuses: [Superseded]\n",
            "error: manifestdocs.yaml:2: `statuses` must list at least one status besides `superseded`\n",
        ),
        (
            "statuses-two-words",
            "name: demo\nstatuses: [in review]\n",
            "error: manifestdocs.yaml:2: status `in review` must be one word\n",
        ),
        (
            "node-tokens-zero",
            "name: demo\nnode_tokens: 0\n",
            "error: manifestdocs.yaml:2: `node_tokens` must be at least 1\n",
        ),
    ];
    for (name, config, expected) in cases {
        let fixture = Fixture::new(name, &[("manifestdocs.yaml", config)]);

        let run = fixture.check("");

        assert_eq!(run.stderr, expected, "{name}");
        assert_eq!(run.code, 2, "{name}");
    }
}

#[test]
fn never_treats_a_briefs_folder_as_a_node() {
    let root = node("fd-000001", "Demo");
    let briefs = node("fd-000002", "Briefs");
    let fixture = Fixture::new(
        "briefs-not-node",
        &[CONFIG, ("demo.md", &root), ("briefs/briefs.md", &briefs)],
    );

    let run = fixture.check("");
    let tree = fixture.run("", &["tree"]);

    assert_eq!(
        run.stdout,
        "briefs/briefs.md:2: error: node ID `fd-000002` under a `briefs/` folder: a folder named `briefs` is never a node, nor is any folder in it\n\
         \n1 node: 1 error\n"
    );
    assert_eq!(run.code, 1);
    assert_eq!(tree.stdout, "Demo (fd-000001, draft)  demo.md\n");
}

#[test]
fn checks_the_links_in_a_briefs_files() {
    let root = node("fd-000001", "Demo");
    let brief = "# Layout\n\n![Grid](grid.png)\n\n![List](list.svg)\n";
    let answers = "# Answers\n\nSee the [brief](brief.md) and [notes](notes.md).\n";
    let fixture = Fixture::new(
        "brief-links",
        &[
            CONFIG,
            ("demo.md", &root),
            ("briefs/layout/brief.md", brief),
            ("briefs/layout/grid.png", "png"),
            ("briefs/layout/answers.md", answers),
        ],
    );

    let run = fixture.check("");

    assert_eq!(
        run.stdout,
        "briefs/layout/answers.md:3: error: broken link `notes.md`\n\
         briefs/layout/brief.md:5: error: broken link `list.svg`\n\
         \n\
         1 node: 2 errors\n"
    );
    assert_eq!(run.code, 1);
}

#[test]
fn lets_the_outer_reserved_folder_decide() {
    let root = node("fd-000001", "Demo");
    let not_a_record = "---\nid: nope\n---\n# A brief named decisions\n";
    let fixture = Fixture::new(
        "reserved-nesting",
        &[
            CONFIG,
            ("demo.md", &root),
            ("briefs/decisions/brief.md", not_a_record),
            ("decisions/briefs/2026-11-09-scope.md", not_a_record),
        ],
    );

    let run = fixture.check("");

    let record = "decisions/briefs/2026-11-09-scope.md";
    let brief = "briefs/decisions/brief.md";
    assert!(
        run.stdout
            .contains(&format!("{record}:2: error: malformed decision ID `nope`"))
    );
    assert!(
        run.stdout
            .contains(&format!("{brief}:2: error: malformed brief ID `nope`"))
    );
    assert!(
        !run.stdout
            .contains(&format!("{brief}:2: error: malformed decision ID"))
    );
    assert!(
        !run.stdout
            .contains(&format!("{record}:2: error: malformed brief ID"))
    );
    assert!(run.stdout.ends_with("1 node: 13 errors\n"));
}
