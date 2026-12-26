---
id: dc-7bc1edb
node: fd-630023
title: "A factory run's spec edits wait in a pull request for a person"
status: accepted
topic: factory-spec-edits
decided_by: "alastair"
date: 2026-11-21
---

**Decision.** A run's changes to nodes, briefs and supporting docs go into one pull request per run, which a person reviews. Only the run's proposed records land without review, and later runs follow them in the meantime.

**Why.** Spec text enters every later run's context in full, while a record enters as one line marked proposed, so holding spec edits limits how far a confused or compromised run can spread. A node has no proposed state to mark an unreviewed edit.

**Rejected.** Landing spec edits with the records. A read-only docs copy for runs, which left no way to propose a spec change.
