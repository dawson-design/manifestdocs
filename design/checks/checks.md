---
id: fd-4cb949
title: "Checks"
status: draft
summary: "Validates a tree, its decision records and its decision briefs, so `check` can gate docs PRs in CI."
---

# Checks

`mfd check` exits non-zero on errors so it can gate CI on the docs repo. With `--strict`, warnings fail it too, for a team that wants CI to hold the tree to them, such as the node size limit. The gate blocks merges only when the docs repo's branch rules require the check.

- Every Markdown file in the tree is UTF-8 text. One that isn't, such as a file saved as UTF-16, is an error, and the rest of the tree is still checked.
- Every node has valid frontmatter, a unique ID, and a double-quoted `title` and `summary`.
- Every reference and link resolves: node IDs, `superseded_by`, and local Markdown links and their anchors in node bodies and supporting docs.
- Superseded nodes name a replacement that exists and isn't the node itself.
- A Markdown file with a node `id` that isn't a node file, such as after a folder or tree rename, is an error. From 1.0, so is a node `id` in any Markdown file under a `decisions/` or `briefs/` folder, such as `briefs/briefs.md`, since a folder with either name is never a node, nor is any folder in it.
- Every decision record has valid frontmatter, a node that exists, and a `supersedes` reference that resolves. An unknown field in a record's frontmatter is a warning, as in a node's.
- At most one accepted decision per `topic` within a node. An accepted record whose `supersedes` names a record that isn't `superseded` is an error, because both would stay in force.
- Warnings for more than one accepted or proposed record per `topic` within a node, and for two records that supersede the same record, because parallel factory runs can each land a proposal on one question.
- From 1.0, every [decision brief](../decision-briefs/decision-briefs.md) has valid frontmatter, a unique ID, a node that owns its `briefs/` folder, and a `supersedes` reference that resolves. Each question has a well-formed heading, a unique ID, and at least two options with unique letters, at most one of them recommended. Fact values are ones the format lists, and media links resolve. A record's `brief` names a brief and question that exist.
- From 1.0, warnings for a brief whose `topic` differs from its folder name, a question with no **Recommendation.**, an unknown fact, a question in a `decided` brief that no accepted record answers, and an `index.html` rendered from another version of its `brief.md` or by another version of the page app.
- From M2, a warning for each decision record whose body is over 300 estimated tokens, a fixed limit, since a record is [a few lines](../decision-records/decision-records.md#record-format) in any tree.
- With GitHub access, every issue in a node's `work` exists, or it's an error. An issue, or a repo, that `gh` can't read is skipped with a `note:`, because `check` doesn't need GitHub. Whenever `manifestdocs.yaml` has a `github` block, `check` also searches the issues in `docs_repo` and in every repo a node lists in `repos`, whether or not any node lists `work`. An issue whose `feature:` line names a node that isn't in the tree, or isn't a node ID, gets a warning on `manifestdocs.yaml`. `check --offline` skips these rules without calling `gh` and without a note, for a check that has to be fast and local, such as the plugin's after-edit hook. CI and a plain `check` run them.
- Warnings: a tree with no root node, one line for each nested tree it skipped, unknown fields in a node's frontmatter, and a file in a node file's position with frontmatter but no `id`.
- From M1, a warning for each node with child nodes whose body is over `node_tokens` in `manifestdocs.yaml`, 2,500 by default, estimated as the [context budget](../context/context.md) estimates tokens. `context` includes the target node and its ancestors in full, so a large ancestor grows the context of every node below it. A node with no child nodes is loaded in full only as the target, so a complex feature there can be as long as it needs. The warning gives the node's estimated size and suggests moving detail into child nodes or a linked supporting doc.
- Optional, when the `github` block sets `check_copied_spec: true`: a warning on a node for each issue linked to it, through `work` or a `feature:` line, whose body copies 50 or more words in a row from the node's body instead of linking to the node. Both are read as the text their Markdown renders, so a link counts by its visible text, and HTML, punctuation and line breaks don't count. A word is a run of letters and digits with any apostrophes inside it, a curly one read as straight, compared without case. `--offline` skips it with the other GitHub rules.
