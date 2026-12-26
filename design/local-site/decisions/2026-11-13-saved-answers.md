---
id: dc-64140c6
node: fd-a8ceae
title: "Saved answers keep the question's text and the picked labels"
status: accepted
topic: saved-answers
decided_by: "alastair"
date: 2026-11-13
---

**Decision.** The page saves answers in local storage under `mfd:brief:<br-id>`, keyed by question ID. Each answer keeps the question's text and the labels of its picked options, so the page flags a reworded question or a removed option.

**Why.** Pitch keyed answers by question text, so rewording a question lost its answer. An ID survives rewording, and the stored text shows when the question changed under the answer.

**Rejected.** Keying by question text. Keying by ID alone, which would apply an answer to a changed question without saying so.
