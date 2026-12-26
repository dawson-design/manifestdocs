---
id: dc-23627f8
node: fd-622eed
title: "Factory runs land their decisions as proposed, and a person accepts them later"
status: accepted
topic: factory-decisions
decided_by: "alastair"
date: 2026-11-21
---

**Decision.** Unattended runs land their records on the docs repo's default branch as `proposed`, without waiting for anyone and whatever `changes` says. Later runs see them in context, marked proposed. A person accepts or rejects them whenever they choose, one at a time or in a batch, so people still make decisions.

**Why.** A fully automated factory has no person to confirm a record during a run, and a record left in an open pull request is invisible to the next run. The proposed status keeps the line between what an agent suggested and what a person decided.

**Rejected.** Letting runs write accepted records that name the agent, which reverses "people make decisions". A reviewer agent that accepts records under a written policy, which reverses the same rule and adds a role the factory must run.
