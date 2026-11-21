---
id: dc-b01f674
node: fd-a8ceae
title: "Served HTML that isn't the app gets a sandbox header"
status: accepted
topic: prototype-sandbox
decided_by: "alastair"
date: 2026-11-13
---

**Decision.** `mfd serve` sends `Content-Security-Policy: sandbox allow-scripts` with every HTML file that isn't the app, and the page frames prototypes with `sandbox="allow-scripts"`.

**Why.** An agent-made prototype opened full size would otherwise share the app's origin, and could read a brief's saved answers.

**Rejected.** Serving prototypes as they are. Refusing to serve HTML, which would rule out prototypes as evidence.
