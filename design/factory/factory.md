---
id: fd-630023
title: "Factory use"
status: draft
summary: "How a fully automated software factory builds each run's context, lands the run's decisions as proposed records, and leaves acceptance to a person."
---

# Factory use

A software factory runs agents with no person in the loop. Its host prepares each run, and the agent works in a container that can't push. Manifest Docs gives the host each run's context and takes back the run's decisions as `proposed` records. Later runs see them at once, and a person accepts or rejects them later. A factory can share a tree with people working in it, as in [solo use](../solo/solo.md) or [team use](../team/team.md).

The requirements below are what a factory's host must do. The factory builds the host; the factory proof checks it against them.

## Before a run

- **Pin the docs.** Once per batch, the host fetches the docs repo and resolves its default branch to a commit. Each run gets its own clone at that commit, such as a `git clone --shared` followed by `git remote set-head origin --auto`, and the host passes `--ref <commit>` to `mfd context`. A fetch during a run then can't move `origin/HEAD` under it, and a shallow CI clone with no `origin/HEAD` still works.
- **Check for stale issues once per docs change.** A scheduled job runs `mfd stale --json` whenever the docs default branch moves. The host skips a stale issue, or sends it to a docs run. `stale` reads every node's history and searches GitHub, so it costs too much to run for each issue.
- **Build the context.** The host runs `mfd context <issue> --ref <commit> --out .context/` and records the docs commit from the context header in the run archive. On a GitHub rate limit, it backs off, or falls back to `mfd context <node>`. `.context/` belongs to the factory: `mfd` writes to stdout, or to the path given with `--out`.
- **Clear old drafts.** The host empties `.manifestdocs/decisions/`, so drafts from an earlier run can't clash.

## During a run

- The agent runs offline commands against a copy of the docs at the pinned commit. The copy is writable, but the container holds no credentials to push it. When another user owns the docs mount, git refuses it until the container's git config trusts it, such as with `git config --system --add safe.directory /docs`. The tool keeps that check rather than overriding it.
- The run's instructions say it's unattended, so the plugin's skills skip confirmation, never push, and list the files they wrote (see [unattended runs](../plugin/plugin.md#unattended-runs)).
- The agent records decisions with `mfd decide --unattended`, which writes `proposed` drafts to `.manifestdocs/decisions/` (see the [write path](../decision-records/decision-records.md#write-path)).
- The agent can answer a [decision brief](../decision-briefs/decision-briefs.md#answered-by-an-agent) by writing the answer block a person would paste.

## After a run

One lander takes each run's output into the docs repo, one run at a time:

1. It takes only new drafts that say `status: proposed`, caps how many one run can land, and scans them for secrets.
2. It places each draft in its node's `decisions/` folder, found with `mfd show <node> --json`, and renames a draft whose file name is taken.
3. It adds the run's code pull request to each record's `source`.
4. It runs `mfd check --offline`, and lands nothing from a run that fails it.
5. It merges the records into the default branch itself, by a pull request it merges or by a push. On a conflict, it fetches and tries again. It never leaves a pull request for a person.

The records land whatever the tree's `changes` setting says, because their `proposed` status is the gate. A nightly job runs the full `mfd check`, with GitHub.

Any other change the run made to its copy of the docs goes into one pull request, `spec/<run>`, which waits for a person. That covers edits to a node's requirements, an `answers.md` file and a brief's status. When the tree is in the code repo, the host moves the run's tree edits out of the code pull request into that one. Later runs follow the run's proposed records in the meantime. Spec text enters every later run's context in full, while a record enters as one line marked proposed, so a confused or compromised run can't rewrite what later runs build to.

## Accepting decisions

A person accepts or rejects proposed records whenever they choose, one at a time or in a batch. One pull request sets each record's status, marks the record each accepted one supersedes as `superseded`, and gives each rejection its reason (see [status](../decision-records/decision-records.md#status)). Until then, `context` lists a node's proposed records after its accepted ones, marked proposed. Later runs see them, and a flood of proposals can't push accepted decisions out of the budget.

## Requirements

### Requirement: Land unattended records as proposed
The host SHALL land a run's records as `proposed` on the docs repo's default branch without waiting for a person, whatever the tree's `changes` setting.

#### Scenario: Run records a decision
- WHEN a run writes one draft with `mfd decide --unattended`, and `mfd check --offline` passes with it in place
- THEN the lander merges it into the default branch, and the next run's context lists it marked proposed

#### Scenario: Draft claims acceptance
- WHEN a run leaves a draft that says `status: accepted`
- THEN the lander lands nothing from that run and reports the file

### Requirement: Hold spec edits for a person
The host SHALL NOT merge a run's changes to nodes, briefs or supporting docs without a person's review.

#### Scenario: Run edits a requirement
- WHEN a run changes a requirement in its copy of the docs and records a decision for it
- THEN the record lands as proposed, and the requirement change waits in the run's `spec/<run>` pull request

### Requirement: Read one docs commit per run
Each run SHALL read the docs at the one commit the host pinned for it.

#### Scenario: The docs move during a run
- WHEN another run's records land while a run is working
- THEN the working run's `context` and `check` still read the pinned commit
