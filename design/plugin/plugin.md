---
id: fd-fd80a6
title: "Claude Code plugin"
status: draft
summary: "Skills, commands and hooks that call the binary from Claude Code and other harnesses that load skills."
---

# Claude Code plugin

The plugin contains no logic. Each skill checks for the binary and calls it through the shell.

| Part | Contents |
|---|---|
| Skills | `manifestdocs-context` (run `context` before planning), `manifestdocs-verify` (check a change against its node), `manifestdocs-decide` (spot, draft and confirm decisions, then open their PR from a worktree, or write them to `.manifestdocs/decisions/` in a sandboxed run), `manifestdocs-author` (write a valid node, propose a change, or draft a node from existing code), `manifestdocs-plan-issue` (draft linked issues and create them with `gh`), `manifestdocs-capture` (move a decision from an issue into docs), `manifestdocs-brief` (write a [decision brief](../decision-briefs/decision-briefs.md), show it, and turn its pasted answers into records or a next round) |
| Commands | The [workflow](#workflow) commands, plus `/mfd:stale`, `/mfd:capture` and `/mfd:brief` |
| Hooks | Session start: inject a one-level tree outline. After edits in a docs repo: run `mfd check` |

## Workflow

A change goes through five steps, each with one command. The binary does no step's judgment, and every GitHub write is a visible `gh` call the user approves.

| Step | Command | What the agent does | Skill | Milestone |
|---|---|---|---|---|
| Explore | `/mfd:explore` | Loads the node's context before planning | `manifestdocs-context` | M1 |
| Propose | `/mfd:propose` | Changes the nodes' requirements and scenarios before any code, adding a node for behaviour no node covers, for the user to review | `manifestdocs-author` | M1 |
| Apply | `/mfd:apply` | Implements the node one requirement at a time, with a test per scenario | `manifestdocs-context` | M1 |
| Verify | `/mfd:verify` | Reports each requirement, scenario and accepted decision as met, not met or contradicted, plus changed behaviour no requirement covers | `manifestdocs-verify` | M1 |
| Record | `/mfd:record` | Reviews the session for decisions, drafts a record for each for the engineer to confirm, edit or drop, and opens a docs PR for the confirmed ones from a worktree | `manifestdocs-decide` | M2 |

Propose grows the tree from the work, so an existing codebase needs no tree up front. Specs change in place, and the skills publish them as [Publishing changes](#publishing-changes) sets out: under the default, `changes: review`, the pull request is the review. [Node body](../tree-format/node-body/node-body.md) sets the requirement format that propose writes and verify reads. Verify only reports, and it's the check before a change is published.

## Briefs

When the engineer faces a decision that's easier to make by looking, or several decisions at once, the agent offers a brief instead of asking in chat. `/mfd:brief` starts one on purpose. The `manifestdocs-brief` skill:

1. Runs `mfd brief new` on the node the questions belong to, then fills in `brief.md`: the questions, their drivers and context, two to four options each with the best evidence it has, and a recommendation. It makes or gathers media with whatever tools the project uses, such as an image generator, a diagram renderer or a prototype, and links it by relative path. It never invents evidence it doesn't have, and labels each option's `Evidence:` honestly.
2. Runs `mfd check`, fixes what it reports, and gives the engineer the brief's URL under `mfd serve`, starting the server when it isn't running, or the path of a page from `mfd brief render`.
3. Waits for the answer block. The engineer can come back to it in a later session; the brief's open questions appear in `context` until they're answered.
4. Writes the block to `answers.md`, drafts the records and any next round as [decision briefs](../decision-briefs/decision-briefs.md#answers) sets out, and publishes the confirmed records with the brief by the `changes` setting.

The skill writes briefs in a docs worktree, as the decide skill writes records, so the main docs clone never switches branches. A brief appears in `context` and `briefs` from other repos once it's published.

## Publishing changes

The skills that edit a tree, such as propose and record, publish each change the way the tree's [`changes` setting](../tree-format/tree-format.md#root-marker) names, and only once the engineer confirms it. An [unattended run](#unattended-runs) publishes nothing. The setting chooses the path the skills take, and the docs repo's branch rules decide what's allowed, so a team that wants every change reviewed also protects its default branch. Capture is the exception: it commits its records on a docs branch and leaves publishing to a person.

### Requirement: Publish by the changes setting
A skill that publishes a tree change SHALL open a pull request under `review` and `proposed`, and SHALL push to the docs repo's default branch with no pull request under `direct`.

#### Scenario: Review
- WHEN `changes` is `review` and the agent publishes a spec change or a decision record
- THEN the skill pushes a branch and opens a pull request with `gh` for the team to review

#### Scenario: Proposed
- WHEN `changes` is `proposed` and the agent publishes a decision record
- THEN the skill opens a pull request that the engineer can merge without review, and the record says `proposed`

#### Scenario: Direct
- WHEN `changes` is `direct` and the agent publishes a spec change or a decision record
- THEN the skill pushes the commit to the default branch, and opens no pull request

#### Scenario: Sandboxed run
- WHEN an unattended run records a decision, under any `changes` value
- THEN `mfd decide` writes to `.manifestdocs/decisions/` and the skill pushes nothing

### Requirement: Fall back to a pull request
Under `direct`, a skill MUST open a pull request when it can't push to the default branch.

#### Scenario: Protected branch
- WHEN `changes` is `direct` and the docs repo's branch rules reject the push
- THEN the skill pushes a branch, opens a pull request with `gh`, and tells the user the push was rejected

#### Scenario: Default branch moved
- WHEN `changes` is `direct` and the default branch has moved since the skill's commit
- THEN the skill rebases onto it once and pushes again, and opens a pull request if the rebase conflicts or the push is rejected again

## Unattended runs

A factory run has no person to confirm anything. When the run's instructions say it's unattended, every skill:

- skips the confirm, edit or drop step, and drafts only what passes the significance test;
- runs `decide` with `--unattended`, and writes nothing to the docs repo's default branch or to GitHub;
- answers a brief only as [an agent may](../decision-briefs/decision-briefs.md#answered-by-an-agent);
- lists every file it wrote in its final message, so the [factory host](../factory/factory.md#after-a-run) can find them.

`AGENTS-snippet.md` carries the same rules for tools that don't load skills.

### Requirement: Run unattended
A skill in an unattended run SHALL NOT wait for confirmation, push, or write to GitHub.

#### Scenario: Recording in a factory run
- WHEN an unattended run makes a decision that passes the test
- THEN `manifestdocs-decide` writes a proposed draft with `decide --unattended`, asks no one, and names the draft's path in its final message

Skills follow the open SKILL.md format so other harnesses can load them. An `AGENTS.md` snippet covers tools without skill support.

The after-edit hook runs `check --offline` on the edited file's tree after a Markdown or `manifestdocs.yaml` edit, so it never calls GitHub. It shows the agent the report only when the tree has errors or can't be checked, such as after a bad config edit, so edits to code and to files outside a tree pass silently. Before 1.0, the plugin installs from the local marketplace in the tool's own repo (see [distribution](../distribution/distribution.md)).
