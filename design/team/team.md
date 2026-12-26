---
id: fd-a15dc3
title: "Team use"
status: draft
summary: "How a team shares one tree across several code repos, with reviewed decisions and a CI check on the docs repo."
---

# Team use

A team keeps one tree that every engineer's sessions read, so a decision made in one person's session reaches everyone else's next session.

## Setup

- The tree lives in a shared docs repo, or in a docs folder of a monorepo. Each engineer clones the docs repo beside the code repos. A workspace [pointer](../tree-format/pointer/pointer.md) in the folder above them, `.manifestdocs/config.yaml` with `tree: <docs clone>`, points every code repo at it.
- `manifestdocs.yaml` has a `github` block naming the `docs_repo`, and nodes list their code repos in `repos`, so `work`, `stale` and `context <issue>` find issues across repos.
- `changes: review`, the default. The docs repo's branch rules require a pull request and the CI check below, and CODEOWNERS can name reviewers for each node folder.
- Each engineer installs with brew and adds the plugin. Agent tools that don't load skills get the same rules from the plugin's `AGENTS-snippet.md`, copied into `AGENTS.md`.

## Docs CI

A workflow on the docs repo installs the tool and runs `mfd check --strict` on every pull request:

```yaml
- run: |
    eval "$(/home/linuxbrew/.linuxbrew/bin/brew shellenv)"
    brew install dawson-design/tap/manifestdocs
    mfd check --strict
  env:
    GH_TOKEN: ${{ github.token }}
```

GitHub's hosted runners come with Homebrew, and on Linux it needs `brew shellenv` first. The token lets `check` run its GitHub rules. When the token can't read a repo, `check` skips that repo's issues with a note.

## Working

- Sessions start from `mfd context`. Engineers confirm the decisions their sessions draft, and each goes out as a pull request that a teammate reviews. Two pull requests that each accept a decision on one topic of one node can't both pass `check`.
- Issues carry `feature:` lines and `spec-ref`, and `mfd stale` runs before planning, so it catches issues planned against an older spec.
- `/mfd:capture` moves decisions settled in issue threads into records.
- One person answers each brief. Teammates read its `brief.md` in the pull request, where it reads as a normal page, and can open its page on their own machine with `mfd serve`.

## Freshness

The tool never fetches. A teammate's context is only as current as their docs clone's last fetch, and the context header shows the commit and its date, so an agent can tell. Fetching the docs clone is part of starting work.

## Requirements

### Requirement: Gate docs pull requests
`mfd check --strict` SHALL exit non-zero on any error or warning, so a required CI job can block the merge.

#### Scenario: Conflicting decisions
- WHEN two pull requests each add an accepted record with topic `page-size` on the same node, and one of them has merged
- THEN `mfd check` on the other reports `accepted_topic_twice` and exits non-zero

### Requirement: One tree for several code repos
Every code repo under a workspace pointer SHALL read the same tree, at the docs repo's default branch.

#### Scenario: Session in a code repo
- WHEN an engineer runs `mfd context fd-7c2e41` in a code repo whose workspace pointer names the docs clone, and the docs clone is on a feature branch
- THEN the context reads the docs repo's default branch, as `origin/HEAD` names it, and the header names that commit
