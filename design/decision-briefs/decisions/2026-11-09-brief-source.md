---
id: dc-9fad564
node: fd-d64520
title: "A brief's source is Markdown, and the binary renders its page"
status: accepted
topic: brief-source
decided_by: "alastair"
date: 2026-11-09
---

**Decision.** An agent writes `brief.md`, with frontmatter and fixed headings for questions and options. `mfd` checks it and renders its page from a kit inside the binary.

**Why.** Markdown reads on GitHub with its images, `check` can report problems by line, and one kit keeps every brief's page the same in every repo.

**Rejected.** A data file read by a page kit copied into each repo, as Pitch does, whose copies drift and which reads poorly on GitHub. Freeform HTML per brief with a metadata block, as Root and Branch does, which agents can't read as context and which looks different every time.
