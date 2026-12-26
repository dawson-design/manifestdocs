---
id: dc-0bf28ad
node: fd-d64520
title: "An agent may answer a brief in an unattended run, and its records are proposed"
status: accepted
topic: agent-answers
decided_by: "alastair"
date: 2026-11-21
---

**Decision.** In an unattended run, an agent may answer a brief with the answer block a person would paste, marked `Answered by: agent (<role>)`. It never answers Revise, defers every question marked `Reversible: no`, and never answers a brief its own run wrote. Its records are proposed, and the brief stays open until a person accepts them.

**Why.** A fully automated factory can't wait for a person on every visual choice. An answered brief keeps the pick linked to its evidence, so the owner can review both later on the local site.

**Rejected.** Factories skipping briefs and recording visual choices as plain records, which loses the evidence side by side. Waiting for a person on each brief, which stops the work that depends on it.
