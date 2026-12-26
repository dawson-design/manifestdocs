---
id: dc-9951771
node: fd-d64520
title: "Brief pages are one SvelteKit app built into the binary"
status: superseded
topic: brief-page-app
decided_by: "alastair"
date: 2026-11-09
---

**Decision.** The brief page and the brief index are one SvelteKit app in `web/`, built into a single HTML file that is committed and embedded in the binary. It uses a small token set based on Carbon and the system font stack, and Playwright tests it in three browsers.

**Why.** One app makes every brief look and behave the same in every repo. Committing the built file means installing the binary needs no Node. Opening from disk and from `serve` behaves differently across browsers, so a manual check would miss regressions.

**Rejected.** A hand-written script and stylesheet, which gets harder to keep consistent as the page grows. Carbon's components and IBM Plex fonts, which would bloat the binary for one page. Building the app from `build.rs`, which would make every Rust build need Node.
