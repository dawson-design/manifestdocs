---
id: fd-54bf4e
title: "Agent context"
status: draft
summary: "Assembles a node's or an issue's context for a coding agent within an approximate token budget."
---

# Agent context

`mfd context --format md --budget <tokens>` writes context for agents. The budget is approximate. The tool estimates tokens as characters divided by three and reserves 10% headroom. That overestimates for tokenizers near four characters per token, and allows for newer tokenizers, such as recent Claude models', that produce more tokens for the same text. It fills the budget in this order: the target node in full, its ancestors in full from the parent up to the root node, linked docs, the issue, then child summaries. From M2, each node's [decisions](../decision-records/decision-records.md#read-path) follow it, one line each, and from 1.0 its [open briefs](#open-briefs) follow its decisions. Ancestors go in full because each states rules that apply to everything below it, such as a game's core rules at the root or a constraint shared by every search filter. In a well-decomposed tree they stay small, and `check` warns about [nodes over the size limit](../checks/checks.md). The tool trims from the end and lists what it left out by path, so an agent can read it. A piece that doesn't fit is left out while later, smaller pieces still go in, and the target node always goes in, even past the budget. Other links always go in, because each is only a path, which the list of what's left out would repeat. Without `--budget`, nothing is trimmed. Either way, the output ends with its estimated size, and the plugin's hooks and skills always pass a budget.

## Linked docs

`context` follows links one hop from the target node's body. Local Markdown files load in order of first appearance, without duplicates, skipping the target and its ancestors. Links inside code spans and fenced blocks don't count. Links to other nodes appear as one-line summaries, and other links, such as images and external URLs, are listed by path. Links inside loaded docs are listed, not followed, so there are no cycles. A link to a file under a `briefs/` folder, such as a brief or its `answers.md`, is listed by path and never loaded, so a brief's options stay out. A linked node that's also an ancestor appears once, in full, and a linked child appears once, in "Around this feature". Broken links are left out, because `check` reports them. A linked doc or decision record that isn't UTF-8 text is listed by path with the other links. One that can't be read for any other reason, such as a file a partial clone lacks, stops `context` with an error that names the file and the commit.

For a node rather than an issue, the header names the node's ID, as in `# Context: fd-7c2e41 (docs main @ 3f9a1c2, 2026-10-27)`. A tree outside git says `(docs not in git)`. When git can't report the working tree's status, the header says `uncommitted changes unknown` rather than claiming the docs are clean.

## Open briefs

An open [decision brief](../decision-briefs/decision-briefs.md) on the target node or an ancestor takes one line: its ID, round and title, then each question that no accepted record answers yet. Its options, evidence and recommendation stay out, so an agent learns that a question is waiting on a person without being steered to an answer. Decided, withdrawn and superseded briefs are left out, because their records carry the outcome. A decision answered from a brief ends with `From br-4c9e21a#D1.`, so an agent can open the brief for the evidence behind it.

## Example

Agent format for an issue:

```markdown
# Context: example-org/cookbook-docs#112 (docs origin/main @ 3f9a1c2, 2026-10-27)

## Issue: Filter by cooking time (Task, open)

Let readers filter search results by cooking time. Acceptance criteria: ...

## Parent work

- #41 Recipe search (Epic, open, 1 of 2 done)
  - #58 Search filters (open, 3 of 5 done)

## Feature: Recipe search (fd-7c2e41, approved)
Path: recipes/search
<full node body>

## Parent: Recipes (fd-2b6f10, approved)
Path: recipes
<full node body>

## Project: Cookbook (fd-3e9d0a, approved)
<full root node body>

## Decisions
- dc-3f1a8c2 (accepted): Search results show 20 recipes per page. Readers rarely scroll past 20 before refining a search.
- dc-5d2c9e0 (accepted): Filters show how many recipes each option leaves. Readers stopped picking filters that emptied the list. Supersedes dc-1a7f3b4: Filters hide options with no results
- dc-77e01b9 (accepted): Search results show as a card grid. Photos stay readable at a glance. From br-4c9e21a#D1.
- dc-8b07e15 (proposed): Filters apply as the reader picks them, not on submit.

## Open briefs
- br-4c9e21a (round 1): Search results layout. Undecided: D2. Should filters stay open after a pick?

## Linked docs
### adr/2026-09-search-engine.md
<full doc>

## Around this feature
- Child: Ranking (fd-91ab5d, draft): <summary>

Omitted for budget: recipes/search/ranking-rules.md (2,400 tokens)
Estimated size: 7,100 of 8,000 tokens
```
