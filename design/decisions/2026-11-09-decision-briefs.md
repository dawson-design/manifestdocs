---
id: dc-e15a060
node: fd-622eed
title: "The tool renders decision briefs and serves them to the local machine"
status: superseded
topic: decision-briefs
decided_by: "alastair"
date: 2026-11-09
---

**Decision.** Manifest Docs renders one page per decision brief, plus an index of briefs, and `mfd serve` shows them to `127.0.0.1` only. It still doesn't host docs, render nodes as pages, render diagrams or call a model.

**Why.** Both pilot projects already make visual decisions on agent-written HTML pages, and each outcome ends up in a log with no link back to its evidence. A brief keeps the question, the evidence and the record linked in the tree.

**Rejected.** Leaving decision pages to each project, which gave two incompatible page kits and decisions written down in four to six places. A hosted site, which the tool still has no reason to run.
