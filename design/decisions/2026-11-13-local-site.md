---
id: dc-d8d1404
node: fd-622eed
title: "Under serve, the tool renders the tree's Markdown as read-only pages"
status: accepted
topic: local-site
decided_by: "alastair"
date: 2026-11-13
supersedes: dc-e15a060
---

**Decision.** `mfd serve` renders briefs, nodes, records and supporting docs as read-only pages, to `127.0.0.1` only, and `mfd brief render` writes brief pages to disk. The tool still doesn't host docs, edit them, render diagrams or call a model.

**Why.** A brief links to specs and records, and a decision is easier to revisit beside the brief it came from. Served as plain text, those links were dead ends.

**Rejected.** Rendering briefs only, as dc-e15a060 had it, which left a brief's links to its specs unreadable in the browser. A hosted or static site, which the tool still has no reason to run.
