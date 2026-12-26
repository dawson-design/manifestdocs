---
id: dc-03e44e4
node: fd-622eed
title: "Choosing between options on the local site is a main goal, and media stay files in the repo"
status: accepted
topic: visual-decisions
decided_by: "alastair"
date: 2026-11-21
---

**Decision.** Choosing between options on the local site is one of the tool's main goals, beside agent context and decision records. The tool stores no media: images, video and prototypes are ordinary files in the docs repo, beside the brief or node that uses them, or links out of it.

**Why.** In both pilots, many of the decisions that reach the owner are picks between pieces of art, and the page that shows them is where the decision gets made. Keeping media as repo files keeps asset management out of the binary and leaves storage to git or Git LFS.

**Rejected.** Keeping the local site a side feature of briefs. Storing or cataloguing media in the tool.
