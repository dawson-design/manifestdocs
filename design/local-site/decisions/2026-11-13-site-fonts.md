---
id: dc-58de37a
node: fd-a8ceae
title: "Each page embeds subsets of its three fonts"
status: accepted
topic: site-fonts
decided_by: "alastair"
date: 2026-11-13
---

**Decision.** Each page embeds WOFF2 subsets of Newsreader, Inter and IBM Plex Mono that cover Latin, Latin-1 and the page's punctuation, about 250 KB in all. Text in other scripts falls back to the system's fonts.

**Why.** The page loads nothing from the network, and the serif headings carry most of the look, while system serifs differ by platform. dc-9951771 rejected IBM Plex to keep one page small, but the page is now the whole local site.

**Rejected.** System fonts only, which is smallest but loses the look and differs on each platform. Embedding only Newsreader. Full font files, several times the size.
