---
id: dc-a4372fd
node: fd-a8ceae
title: "Options sit in a responsive grid of figure cards"
status: accepted
topic: option-layout
decided_by: "alastair"
date: 2026-11-13
---

**Decision.** A question's options sit in a grid, `auto-fill, minmax(250px, 1fr)`, of cards with the media first and a caption below. The caption's label is the pick control, and only the label toggles a pick.

**Why.** Options are judged side by side on a desktop and one at a time on a phone. Pitch's gate kit showed that toggling only on the heading stops zooming or playing media from changing a pick.

**Rejected.** Stacking options full width, which hides the comparison. A carousel, which hides all but one option.
