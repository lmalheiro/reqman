---
version: 1
status: draft
title: No later change undone
relationships:
  deriveReqt:
  - HLR-EDIT.UNDO-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF what an edit wrote has changed since, THEN reqman shall refuse to undo the edit, and name the file that has changed.

*Rationale:* undoing gives files back the text that they held before the edit. Where somebody has changed one since, that would take away their change too.
