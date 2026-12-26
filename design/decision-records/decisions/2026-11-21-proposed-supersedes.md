---
id: dc-e35d40c
node: fd-ae6745
title: "A proposed record leaves the record it supersedes in force until it's accepted"
status: accepted
topic: proposed-supersedes
decided_by: "alastair"
date: 2026-11-21
---

**Decision.** `decide` marks the record a new one supersedes only when the new one is accepted. Whoever accepts a proposal marks its predecessor in the same change, and `check` reports an accepted record whose predecessor isn't marked.

**Why.** Factory runs land proposals that no one has reviewed. Marking the older record at once let an unreviewed proposal hide an accepted decision from context, and rejecting the proposal didn't bring the older one back.

**Rejected.** Marking on write, as before. Marking on write and restoring the older record when a proposal is rejected, which needs a second edit for every rejection.
