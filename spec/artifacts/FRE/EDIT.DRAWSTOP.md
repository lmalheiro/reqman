---
version: 1
status: draft
title: Diagram that cannot be drawn
relationships:
  deriveReqt:
  - HLR-EDIT.PREVIEW-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF the source of a diagram that a human user edits cannot be drawn, THEN reqman shall show the reason at the line of the source that it concerns, and keep showing the last picture that the diagram had.

*Rationale:* half of what an author types cannot be drawn until the other half follows. A picture that went each time would take away what the author is working on.
