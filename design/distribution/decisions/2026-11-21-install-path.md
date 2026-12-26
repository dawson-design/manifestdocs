---
id: dc-932bd94
node: fd-f44774
title: "Homebrew is the main install path"
status: accepted
topic: install-path
decided_by: "alastair"
date: 2026-11-21
---

**Decision.** People, CI and factory images install with `brew install dawson-design/tap/manifestdocs`, on macOS and Linux. Releases start at 0.x, before 1.0, so the pilots and the factory install with brew from the start. dist's shell installer is the fallback, and `cargo install` is for contributors.

**Why.** One install path everywhere means the pilots and the factory proof run what 1.0 users will run, and the release path is proven before the release.

**Rejected.** The shell installer as the container path. `cargo install` from a clone until 1.0, which leaves the release path untried until the release.
