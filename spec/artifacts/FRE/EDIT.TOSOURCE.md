---
version: 1
status: draft
title: From a picture to its source
relationships:
  deriveReqt:
  - HLR-EDIT.PREVIEW-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user who edits a body selects a text in the picture of one of its diagrams, reqman shall move the cursor to the line of the source that draws the text.

*Rationale:* the source of a sequence diagram runs to a hundred lines and more, which do not look like what they draw. The author sees in the picture what to change.
