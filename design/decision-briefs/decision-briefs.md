---
id: fd-d64520
title: "Decision briefs"
status: draft
summary: "Lays out open questions with options, visual evidence and a recommendation on a local page, and links each answer to the decision record it becomes."
---

# Decision briefs

Some decisions are made by looking: concept art, screen mockups, a C4 container diagram, a sequence diagram, a user journey, a prototype from a spike. A chat or a terminal can't show them side by side. A decision brief can. An agent writes the options, their evidence and a recommendation in one Markdown file. The tool renders it as a page where the engineer picks options and adds notes. The page compiles the answers into one block of text, and the engineer pastes it back to the agent. The agent then drafts one [decision record](../decision-records/decision-records.md) per answered question, and each record links back to the brief.

A brief is a place to deliberate, and a record is the decision. A brief never puts anything in force, and `context` gives agents its open questions, never its options, so an agent doesn't decide a question that's waiting on a person.

The format doesn't depend on the domain. Media is any image, video or local HTML page, so the evidence can be game art, web or mobile screens, or diagrams that another tool renders to SVG, such as Mermaid, PlantUML, D2 or Structurizr. The tool never renders diagrams and never calls a model.

## Where a brief lives

Each brief is a folder under its node's `briefs/` folder, named after its topic:

```text
recipes/search/briefs/search-layout/
  brief.md      the source of truth, which reads as an ordinary page on GitHub
  list.svg      media, linked from brief.md
  grid.png
  grid-proto.html
  index.html    the page `mfd brief render` writes; optional to commit
  answers.md    the pasted answers, verbatim, once they come back
```

A folder named `briefs` is never a node, and the files under it aren't supporting docs, so `stale` doesn't watch them. A brief's media can also live elsewhere in the repo, such as a shared `art/` folder, linked by relative path.

Whether to commit `index.html` is the team's choice. `mfd serve` renders the page from `brief.md` on every request, so a brief needs no committed page to be viewed. A committed page lets people open it from a clone without the tool. Large media is a matter for git, such as Git LFS, and not for the tool.

## Format

```markdown
---
id: br-4c9e21a
node: fd-7c2e41
title: "Search results layout"
topic: search-layout
status: open
round: 1
supersedes: null
date: 2026-11-09
---

Intro: what this brief is for and what to read first, such as the
[ranking rules](../../ranking-rules.md).

## D1. How should results be laid out?

- Blocks: The results component and its tests
- Pick: one
- Reversible: yes

**Drivers.**
- Photos readable at a glance
- Works at phone width

Context: the current state and the references that matter.
![Current results page](current.png)

**Recommendation.** (b), because it meets both drivers and the prototype held up on a phone.

### a. Dense list
- Evidence: mockup

Fits more results per screen. Photos shrink to thumbnails.
![List mockup](list.svg)

### b. Card grid (recommended)
- Evidence: prototype

![Grid mockup](grid.png)
[Hover prototype](grid-proto.html) · [Scroll clip](scroll.mp4)
```

### Frontmatter

| Field | Rule |
|---|---|
| `id` | `br-` and 7 lowercase hex characters, unique in the tree. `mfd brief new` fills it in |
| `node` | The node whose `briefs/` folder holds the brief |
| `title` | Double-quoted, as a node's title |
| `topic` | Kebab case, the same as the brief's folder name |
| `status` | `open`, `decided`, `withdrawn` or `superseded` |
| `round` | 1 or more; defaults to 1 |
| `supersedes` | The `br-` ID of the previous round, or `null` |
| `date` | `YYYY-MM-DD`, when the round was written |

### Body

- Text before the first question is the intro.
- Each question is a level-2 heading, `## D<n>. <question>`. Its ID, such as `D1`, is unique in the brief, and a later round keeps the IDs of the questions it carries over.
- A question can start with a list of facts, one `Key: value` item each:
  - `Blocks:` names the work waiting on the answer.
  - `Pick:` is `one`, the default, or `any`, for a question that takes several options.
  - `Other:` is `yes`, the default, which offers a free-text answer, or `no`.
  - `Reversible:` is `yes` or `no`, and is optional. A one-way decision deserves more evidence, and its record needs its drivers and rejected options.
- **Drivers.** is an optional list of what the answer must achieve. The recommendation cites them, and they become the record's **Why.**
- Prose and media after the facts are the question's context: reference material, such as a mood board or a current-state diagram, which the page shows apart from the options and offers no pick for.
- **Recommendation.** names one option and says why. When its paragraph holds no other text, the recommendation is the next block, if that's a list or a paragraph that doesn't open with **Drivers.** or **Recommendation.**
- Each option is a level-3 heading, `### <letter>. <label>`, with an optional `(recommended)` at the end. Its letter is unique in the question. An option can start with one fact, `Evidence:`, which is `sketch`, `mockup`, `prototype`, `spike` or `measurement`, so the engineer knows whether to judge direction or detail. The rest is its detail: trade-offs and media.
- An opening list holds facts when every item is one `Key: value` line, and either at least one name is known, in any capitals, or every name starts with a capital. `check` warns about each unknown name in it. Any other list is context, or an option's detail.

Media is an ordinary Markdown image or link with a relative path. The page shows images, including SVG, as zoomable figures. It plays a link to a local `.mp4`, `.webm` or `.mov` file as video, and opens a link to a local `.html` file, such as a prototype, in a sandboxed frame. Other links stay links.

## The page

`mfd brief render` writes `index.html` beside `brief.md`: one self-contained file that works from disk or from `mfd serve` and loads nothing from the network. Every brief is the same app, so briefs look and behave the same in every repo, and upgrading the tool upgrades them all. The page offers each question's options as choices, plus Other when it's allowed, Revise and Defer, saves answers in the browser, and copies the answer block. The [local site](../local-site/local-site.md#brief-page) sets out its layout, states and look.

## Answers

Each question gets one answer, in words that borrow from how architects stamp submittals:

| Answer | Meaning | What follows |
|---|---|---|
| Pick | Go with these options | A record |
| Pick with changes | Go with this option, changed as noted | A record whose **Decision.** carries the changes |
| Other | None of these; do this instead | A record |
| Revise | Nothing here is ready; change what the notes say | A new round of the brief |
| Defer | Not now | The question stays open |

The answer block names the brief, so it works pasted into any session:

```text
Brief: Search results layout
Brief id: br-4c9e21a
Node: fd-7c2e41
Round: 1
Date: 2026-11-10
Answered: 2 of 3

D1. How should results be laid out?
Answer: (b) Card grid, with changes: three columns on desktop, not four
Notes: The hover prototype sold it.

D2. Should filters stay open after a pick?
Answer: revise: show me a version with filters in a drawer

General notes:
Keep the filters' order from the current page.
```

`Answered: n of m` counts only questions with no accepted record, and the block leaves out questions an accepted record already decided. A question whose records are only proposed stays open, so the engineer can review an agent's pick. The `General notes:` lines come last, and only when the engineer wrote some.

The `manifestdocs-brief` skill turns the block into records. It writes the block verbatim to `answers.md`, then drafts a record for each question answered Pick, Pick with changes or Other, with `brief: br-4c9e21a#D1`, and the engineer confirms, edits or drops each one before `mfd decide` writes it. When any question was answered Revise, the skill writes the next round as a new brief, with `mfd brief new --supersedes`. The new round carries the revised questions and drops the decided ones. When every question has an accepted record, the skill sets `status: decided`. A brief no longer needed is set to `withdrawn` by hand. The records and the brief go out together, published by the tree's `changes` setting.

### Answered by an agent

In an unattended run, such as a [factory](../factory/factory.md) run, an agent can answer a brief in place of a person:

- It reads `brief.md` itself, because `context` lists a brief's open questions but never its options.
- It answers each question Pick, Pick with changes, Other or Defer, never Revise, so runs can't loop through rounds.
- It defers every question marked `Reversible: no`, and never answers a brief its own run wrote.
- Its answer block adds `Answered by: agent (<role>)` after `Date:`, and its records are `proposed`, each with its `brief` link.

The brief stays `open` until a person accepts the records. Its page links each question to the agent's proposed record, and the engineer agrees by picking the same option, or answers differently. On paste-back, the skill accepts the agent's record when the engineer picked the same option unchanged, and otherwise drafts a record that supersedes it. The agent's `answers.md` and any change to the brief's status go through the factory's pull request for a person, as [factory use](../factory/factory.md#after-a-run) sets out.

## Viewing

`mfd serve` serves the docs clone's working tree to the local machine only, so the engineer can open briefs in any browser, including a harness's browser pane. `/` lists every brief, a brief's folder URL shows its page rendered from `brief.md` on each request, and an open page updates in place while an agent edits the brief. The [local site](../local-site/local-site.md#serving) sets out the routes, live updates and the server's limits.

## Requirements

### Requirement: Validate briefs
`check` SHALL validate each brief's frontmatter, questions, options and media links, and each record's `brief` link.

#### Scenario: Too few options
- WHEN a question has one option
- THEN `check` reports `too_few_options` as an error on the question's line

#### Scenario: Record names a missing question
- WHEN a record says `brief: br-4c9e21a#D9` and the brief has no D9
- THEN `check` reports `brief_question_not_found` as an error on the record

### Requirement: Link answers to records
Each record drafted from a brief SHALL name the brief and question it answers.

#### Scenario: Pick with changes
- WHEN the engineer answers D1 with "(b), with changes: three columns" and confirms the draft
- THEN `mfd decide` writes a record with `brief: br-4c9e21a#D1` whose **Decision.** includes the change

#### Scenario: Revise
- WHEN the engineer answers D2 with "revise"
- THEN no record is written for D2, and round 2 of the brief carries D2 with `supersedes: br-4c9e21a`

#### Scenario: An agent answers
- WHEN an unattended run answers a brief whose D1 can be reversed and whose D2 is marked `Reversible: no`
- THEN the run writes a proposed record for D1 with `brief: br-4c9e21a#D1`, its answer block defers D2, and the brief stays `open` with D1 linked to its proposed record

### Requirement: Keep open questions in context
`context` SHALL list each open brief on the target node and its ancestors, with its undecided questions, and SHALL NOT include their options.

#### Scenario: Open question
- WHEN a node has an open brief whose D1 has no accepted record
- THEN the node's context lists the brief with D1's question, and an agent planning the node sees it's waiting on a decision

## Later

- Lining options up side by side by view, such as each option's title screen or container diagram.
- Notes pinned to a point on an image, a time in a video, or a region of a prototype.
- A comparison table that scores each option better, same or worse than the recommendation, per driver.
