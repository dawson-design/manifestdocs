---
id: dc-2871efd
node: fd-d64520
title: "Answers come back by paste, and the brief server only reads"
status: accepted
topic: brief-answers
decided_by: "alastair"
date: 2026-11-09
---

**Decision.** The page compiles answers into a text block that the engineer pastes to the agent, which drafts the records for the engineer to confirm. `mfd serve` is read-only, rendering briefs on each request and reloading pages when files change.

**Why.** Pasting keeps the engineer confirming each record, as for any other decision, and keeps the binary from writing on its own. Live reload lets the engineer watch a brief change as the agent edits it.

**Rejected.** A server that writes records from the page, which skips the engineer's confirmation and gives the binary a second write path. Opening pages only from disk, which loses live reload.
