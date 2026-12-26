---
id: fd-622eed
title: "Manifest Docs"
status: draft
summary: "A CLI that adds shared, living context on top of GitHub: a feature tree in a docs repo, focused agent context, shared decision records, and a local site for choosing between options."
---

# Manifest Docs (`mfd`)

**Owner:** Alastair Dawson · **Domain:** manifestdocs.ai

Manifest Docs is a command-line tool that adds shared, living context on top of GitHub and GitHub Enterprise. It turns a folder of Markdown in a docs repo into a feature tree that agents and people can walk, and its files read as ordinary pages on GitHub without the tool. Each node is a folder with the requirements and decisions for one feature. The tool links nodes to work in GitHub Issues and flags issues whose requirements changed after planning. It also assembles focused context for coding agents and records the decisions engineers make during coding sessions, so every person and agent on the project shares them.

Many decisions are made by looking, at art, screen mockups, diagrams or prototypes. For these, an agent writes a decision brief, and the tool shows it on a local site. There a person compares the options side by side, picks an answer to each question, and copies the answers back for the agent to turn into decision records. The same site shows the tree's nodes, records and docs, so a decision can be revisited beside the evidence it came from. The tool stores no images itself. They're ordinary files in the docs repo, beside the brief or node that uses them, and Markdown links point at them.

It ships as one Rust binary (`manifestdocs`, alias `mfd`) and a thin Claude Code plugin. Git stores the tree and its history. GitHub hosts and reviews it. The binary reads from GitHub and never writes to it, and anything that git, GitHub, `gh` or a Markdown link already does stays out of the tool. There is no hosted service, database or account; `mfd serve` shows decision briefs and the tree's pages to the local machine only.

The [product brief](product.md) covers the problem, users, concepts, prior art and success measures. [Architecture](architecture.md) covers the language, crates and local folder, the [data model](data-model.md) covers the types and the rules `check` enforces, and [milestones](milestones.md) set the build order.

## Goals

1. Give agents the right context for an issue in one command, within a token budget.
2. Keep requirements and decisions in versioned docs, and keep work in GitHub Issues.
3. Show when an issue's requirements changed after it was planned.
4. Turn significant decisions from coding sessions, issue threads and agent results into shared, reviewed records in the docs repo.
5. Let people compare options and pick between them on a local site, from visual evidence such as art, screen mockups, diagrams and prototypes, and keep each decision linked to the brief and evidence it came from.
6. Work offline inside a sandbox with no credentials.
7. Run in any agent harness that has a shell.
8. Keep the docs tree readable on GitHub, as ordinary pages, for people who don't have the tool.

## Non-goals

- Replacing GitHub Issues, Projects or any work tracker.
- Supporting work trackers other than GitHub Issues. The tool is a layer on GitHub.
- Writing to GitHub. Agents create issues, comments and pull requests with `gh`, and push docs changes with `git`, so the harness's permission rules see each write.
- Tracking dates, order, priority or delivery. GitHub Projects covers them.
- Search and history commands. `rg` and `git log --follow` cover them.
- Storing or managing images, video, diagrams, style guides or external references. The docs repo can hold them as ordinary files, beside the [decision brief](decision-briefs/decision-briefs.md) or node that uses them, reached by Markdown links. The tool checks those links and shows the files, but never edits, generates or catalogues them, and never renders a diagram. Large files are a matter for git, such as Git LFS.
- Hosting docs, publishing the tree as a website or providing a web editor. The tool renders the tree's Markdown as read-only pages only under `mfd serve`, for the local machine, and writes only brief pages to disk.
- Running an MCP server in the first release.
- Storing data outside git and GitHub.
- Managing agent working memory for a single task. Dex, beads and Claude Code's built-in tasks already cover that.

## Rules the tool supports

- Issues point to docs and never restate them.
- A decision is in force once it's accepted. A proposed record is visible, marked proposed, until a person accepts or rejects it. Comments and sessions can discuss either.
- People make decisions. Agents notice and draft them, and a person confirms, in the session or later.
- The binary never calls a model. Agents do the judgment; Manifest Docs stores, validates and retrieves.
- The binary reads from GitHub and never writes to it. Agents write with `gh`.
- Each link is recorded in one place. A feature node lists its top-level work items, and their sub-issues inherit the link.
- An issue can record the docs commit it was planned against. Without one, the tool uses the docs commit from when the issue was created.
- Images, video, diagrams, style guides and external references are reached by Markdown links and are never features. Media can sit in the docs repo as ordinary files.

## Features

- [Tree format](tree-format/tree-format.md)
- [CLI](cli/cli.md)
- [Agent context](context/context.md)
- [Checks](checks/checks.md)
- [Links to work](work-links/work-links.md)
- [Decision records](decision-records/decision-records.md)
- [Decision briefs](decision-briefs/decision-briefs.md)
- [Local site](local-site/local-site.md)
- [Claude Code plugin](plugin/plugin.md)
- [Distribution](distribution/distribution.md)

## Ways to use it

- [Solo use](solo/solo.md)
- [Team use](team/team.md)
- [Factory use](factory/factory.md)
