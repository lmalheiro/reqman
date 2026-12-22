---
version: 1
status: draft
title: Formulas set in the text
relationships:
  deriveReqt:
  - HLR-VIEW.READ-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a client displays a body or the text of a section that holds a formula, reqman shall show the formula set at its place in the text, with each power, index, fraction, root and matrix where the published PDF sets it.

*Rationale:* bodies hold formulas in the notation of amsmath ([FRE-EDIT.MATH-01](EDIT.MATH.md)), which is written to be set, not read: a reader of `1.7 \times 10^{38}` sets it in their head. The stakeholder could not write $1.7 \times 10^{38}$ in a requirement so that a client showed it as a number.
