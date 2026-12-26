---
id: fd-a6f7e0
title: "Solo use"
status: draft
summary: "How one developer keeps a personal project's specs, decisions and visual choices in a tree in the project's own repo."
---

# Solo use

One developer works on a personal project on GitHub, with agents doing much of the work. The tree keeps the project's specs and decisions where every session finds them, and the local site is where the developer makes visual choices, such as art.

## Setup

1. Install with `brew install dawson-design/tap/manifestdocs`, then add the plugin from the marketplace (see [distribution](../distribution/distribution.md)). The plugin's session-start hook shows the tree's outline, and its after-edit hook runs `check`.
2. Put the tree in the code repo: in a `docs/` folder with a committed [pointer](../tree-format/pointer/pointer.md), or at the repo root. Start it with `mfd init`.
3. In a repo that already has docs, start with a thin tree: a few nodes whose bodies link the existing docs, which stay where they are. Moving them would break their relative links, such as links into an asset folder. Nodes grow as `/mfd:propose` reaches each feature.
4. Keep `changes: review`, the default, and merge your own docs pull requests. Use `direct` only if you push straight to the default branch.

## Working

- Each session starts from `mfd context`, then works through `/mfd:explore`, `/mfd:propose`, `/mfd:apply`, `/mfd:verify` and `/mfd:record`.
- Project decisions go in records, and personal preferences stay in the harness's memory. A project's memory notes often hold decisions; moving them into records lets every session, and any later collaborator, see them.
- Visual choices, such as art, screen mockups or prototypes, go through a [decision brief](../decision-briefs/decision-briefs.md) on the [local site](../local-site/local-site.md). The media are ordinary files in the repo, beside the brief or node that uses them.

## Without GitHub Issues

A tree with no `github` block still has the tree, `context <node>`, records, briefs and the local site. `work`, `stale`, `context <issue>` and the GitHub rules in `check` are off, so nothing tells an agent that its task's spec changed after it was planned. A project that tracks work in a file, such as a tracker table, links nodes from its rows and plans each task from `context <node>`.

## Requirements

### Requirement: Work without GitHub
A tree with no `github` block SHALL support `tree`, `show`, `context <node>`, `check`, `decide`, `decisions` and briefs without calling `gh`.

#### Scenario: Personal project with a tracker file
- WHEN a tree has no `github` block and the developer runs `mfd context <node>`
- THEN the context has the node, its ancestors, linked docs and decisions, and `gh` is never called

### Requirement: Adopt existing docs in place
A node SHALL be able to link supporting docs anywhere in its tree, so existing docs needn't move into node folders.

#### Scenario: Thin tree over existing docs
- WHEN a tree sits at the repo root, and the node `rules/rules.md` links `../docs/rules.md`
- THEN `check` resolves the link, and `context` for the node loads the doc under "Linked docs"
