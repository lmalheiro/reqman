---
version: 2
status: draft
title: New artifact started from another
relationships:
  deriveReqt:
  - HLR-EDIT.STRUCTURED-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user starts a new artifact from another one, or from an obligation that no artifact meets, reqman shall propose the new artifact's type, its relationship to the other one, its SUBID and, where the specification holds artifacts of that type already, its obligations and its place in the document.

The type and the relationship are those that the obligation asks for, or those that the user chooses among the ones which most often point at artifacts of the other one's type. The obligations and the place are those that artifacts of the new one's type usually have.

*Rationale:* the artifacts of one type are alike in all but their text. What the author would otherwise copy from a neighbour, reqman can propose.
