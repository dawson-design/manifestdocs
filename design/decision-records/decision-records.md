---
id: fd-ae6745
title: "Decision records"
status: draft
summary: "Records decisions from coding sessions as reviewed files in the docs repo that every engineer and agent reads."
---

# Decision records

This is the shared-memory core of Manifest Docs. Decisions made during coding sessions become records in the docs repo that every engineer and agent on the project reads.

## Record format

One file per decision, in the node's `decisions/` folder, named by date and topic. Separate files avoid merge conflicts when several sessions write at once.

```markdown
---
id: dc-3f1a8c2
node: fd-7c2e41
title: "Search results show 20 recipes per page"
status: accepted          # proposed | accepted | superseded | rejected
topic: search-page-size
decided_by: octocat       # optional
date: 2026-10-28
source: [example-org/cookbook-web#212]
applies_to: [example-org/cookbook-web:src/search/page.ts]
supersedes: null
brief: null               # optional, from 1.0: br-4c9e21a#D1
---

**Decision.** Search shows 20 recipes per page.

**Why.** Readers rarely scroll past 20 results before they refine a search.

**Rejected.** Infinite scroll, which broke the back button on recipe pages.
```

`decided_by` is optional, for teams whose records don't name people. `source` lists issues and pull requests, never harness session IDs. `applies_to` lists the code a decision affects, as `repo:path` text or links for readers, and the tool doesn't check it. `brief` names the [decision brief](../decision-briefs/decision-briefs.md) question the record answers, and `check` confirms that the brief and the question exist.

A record captures one choice in a few lines. `check` warns when its body is over 300 estimated tokens, counted as `context` counts them: a choice that needs more is a spec change or an [ADR](#promotion).

## What counts as significant

The `manifestdocs-decide` skill gives agents a short test. Record a decision when the engineer:

- chooses between real alternatives
- fills a gap in a spec or departs from one
- sets a convention that others should follow
- rejects an approach and says why
- learns an outside constraint, such as an API limit or a vendor quirk

Skip personal preferences, which belong in the agent's local memory. Skip details that the code or the commit message already makes plain. Records go to a shared repo, so they never include secrets or personal data.

## Capture

**During a session.** When the engineer makes a call that passes the test, the agent drafts a record and asks the engineer to confirm, edit or drop it. On confirmation, the agent runs `mfd decide`. When a record names a decider, it's the engineer; the agent is never the decider.

When a decision changes what a feature does, the agent also edits the node's requirements in the same docs commit. The spec then states the behaviour, and the record keeps the why and the rejected options. A record that supersedes another names the old choice under **Rejected**, with the reason it was dropped.

**From a brief.** When the engineer pastes back a brief's answers, the agent drafts one record per answered question, each with `brief` set, and the engineer confirms each one as during a session. The brief's **Drivers.** become the record's **Why.**, and its other options become **Rejected.** A record from a brief goes on the brief's node.

A decision that applies to several nodes goes on their nearest common ancestor, which `context` loads for each of them. One that applies to no node goes on the root node.

**On demand.** `/mfd:record` asks the agent to review the session and propose any decisions it missed, before the transcript is compacted or closed. When nothing passes the test, the agent says there's nothing to record. No hook prompts for this, because Claude Code has no hook that can keep a session going as it ends.

## Status

`decide` sets the status from the tree's `changes` setting. Under `review`, it writes `accepted`, because the PR review is the approval. Under `proposed`, it writes `proposed`, and a later one-line PR accepts the record. Under `direct`, it writes `accepted`, because the team has chosen to put changes in force without review. Unattended runs always write `proposed`, and a factory lands those records without waiting for a person, whatever `changes` says (see [factory use](../factory/factory.md#after-a-run)). A record gets the same status whether an agent or a person drafted it; `decided_by` and git history show who. Reviewers reject a record by setting `rejected` with the reason and merging it, not by closing the PR, so the record still stops the same idea from coming back.

A decision is in force once it's accepted. A person accepts or rejects proposed records whenever they choose, one at a time or in a batch. `mfd decisions --json` lists them with their status. One PR changes each record's `status` line, marks the record each accepted one supersedes as `superseded`, and adds each rejection's reason to its **Rejected.** paragraph.

## Input

`mfd decide --file <path>` reads one record in the on-disk format, and `--file -` reads it from stdin. The tool fills in `id`, `date` and `status`, and rejects a supplied `id`, an unquoted `title`, unknown fields and a status the repo setting forbids. It reports every validation error in one pass, each with the field, line and fix, and exits non-zero; `--json` returns the errors as an array. `--dry-run` prints the final record and its path without writing. Rerunning with the same node, topic and body exits 0 and prints the existing path, and a different body fails with a suggestion to use `supersedes`. `--unattended` marks factory runs, because agent shells often have no terminal to detect. An unattended run rejects `decided_by`, because the agent is never the decider, and any status but `proposed`.

## Write path

`decide` writes the record and prints its path. When an accepted record has `supersedes`, `decide` also changes the older record's `status` line to `superseded`, and prints that path too. A proposed record leaves the older record in force until someone accepts the new one, so an unreviewed proposal never hides an accepted decision; `context` then shows both. Whoever accepts it marks the older record in the same change, and `check` reports an accepted record whose predecessor isn't marked. A record that supersedes one from the same day gets the next free name, such as `2026-10-28-search-page-size-2.md`. It never branches or commits, and it warns when the docs clone it writes to has uncommitted changes, or commits that aren't on its default branch, `origin/HEAD`. A fresh branch from the default branch, such as the skill's worktree, gets no warning.

| Setting | Interactive session | Sandboxed factory run |
|---|---|---|
| Where `mfd decide` writes | The node's `decisions/` folder in a git worktree of the docs repo, on a new branch from the default branch. The `manifestdocs-decide` skill creates the worktree, so the main docs clone never switches branches | `.manifestdocs/decisions/` in the code repo's working directory, because the docs mount is read-only |
| What happens next | The skill commits, publishes by the tree's `changes` setting, as [the plugin](../plugin/plugin.md#publishing-changes) sets out, and removes the worktree. With `changes: review` it opens a PR with `gh` for the team to review; with `changes: proposed` it opens one the engineer can merge directly; with `changes: direct` it pushes to the default branch, and opens a PR only when that push fails | The factory host lands the records on the default branch as `proposed`, without waiting for a person and whatever `changes` says, as [factory use](../factory/factory.md#after-a-run) sets out |
| Confirmation | The team reviews the PR, or a later review flips `proposed` to `accepted`. With `changes: direct`, the push puts the record in force | A person accepts or rejects the records later, one at a time or in a batch |

When the tool creates `.manifestdocs/decisions/`, it writes a `.gitignore` containing `*` inside it, so drafts never get committed to a code repo, while a [pointer](../tree-format/pointer/pointer.md) beside it can be. `--out <dir>` overrides the folder. An unattended run, or an `--out` folder outside the tree, leaves the tree's records as they are, so `decide` never writes to a read-only docs mount. An unattended record is always proposed, so nothing it supersedes is marked until a person accepts it.

When the tree is in the working repo, the skill creates the worktree from that repo, and the record is still published on its own, apart from the code.

`changes` decides how people's sessions publish. A solo developer who merges their own docs PRs, or a team whose changes need review before they take effect, uses `changes: review`; `proposed` suits a tree whose records should land fast and be confirmed later. A factory's unattended records don't follow it.

## Read path

Other sessions see a record once it reaches the docs repo's default branch, by a merged PR or a direct push, and their docs clone fetches. `mfd context` includes accepted decisions for the node and its ancestors. It also lists proposed decisions, marked as proposed. Superseded and rejected records are left out; `mfd decisions` lists them. A rejected record still prevents the next session from proposing the same idea without a new reason. It never expires: revisiting it takes a new record that supersedes it and gives the new reason.

Each decision takes one line in `context`: its ID, status and title, and the first sentence of its **Why.** paragraph. When a record supersedes another, its line ends with the older record's ID and title, as `Supersedes dc-1a7f3b4: <title>`. The tool reads these from the older file, so nothing is stored twice. Only the immediate predecessor appears, and `mfd show <dc-id>` prints a record in full with the chain it supersedes. Each node's decisions go into the budget right after the node: accepted ones first, then proposed ones, each newest first. Trimming works from the farthest ancestor inward, and within a node it drops proposed decisions before accepted ones, so a flood of proposals can't push that node's accepted decisions out of the budget. A record's length doesn't change its cost in context, so a node can gather many decisions without crowding out its spec.

## Promotion

When a decision changes an approved spec or spans several nodes, the agent drafts an ADR from the record, in the docs repo's own ADR format. Once the ADR merges, the record links to it and its status becomes `superseded`.

## Requirements

### Requirement: Keep the older decision until acceptance
`decide` SHALL mark the record a new one supersedes only when the new record is accepted.

#### Scenario: A proposal supersedes an accepted record
- WHEN `decide` writes a proposed record with `supersedes: dc-1a7f3b4`, and dc-1a7f3b4 is accepted
- THEN dc-1a7f3b4 stays accepted, and `context` lists both, the proposal marked proposed

#### Scenario: Accepted without marking the older record
- WHEN a record that supersedes dc-1a7f3b4 is accepted, and dc-1a7f3b4 isn't `superseded`
- THEN `check` reports `predecessor_not_superseded` as an error on the newer record

### Requirement: Unattended records are proposals
An unattended `decide` SHALL write only proposed records that name no decider.

#### Scenario: A run names a decider
- WHEN `decide --unattended` reads a draft with `decided_by: octocat`
- THEN it writes nothing, and reports the `decided_by` field and its line

#### Scenario: A run claims acceptance
- WHEN `decide --unattended` reads a draft with `status: accepted`
- THEN it writes nothing, and reports the `status` field and its line

### Requirement: Accepted decisions first
`context` SHALL list each node's accepted decisions before its proposed ones.

#### Scenario: A node with many proposals
- WHEN a node has one accepted record and ten newer proposed ones, and the budget fits only three decision lines for it
- THEN its context keeps the accepted record and the two newest proposals

