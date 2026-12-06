---
version: 1
status: draft
title: Mathematical notation
relationships:
  deriveReqt:
  - HLR-EDIT.RICH-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall let an artifact's body hold mathematical notation that can express every formula that LaTeX's mathematics mode writes with the amsmath package.

*Rationale:* the bodies of `reqman.sty` specifications write their formulas in that notation, and keep them on import ([HLR-INTEROP.IMPORT-01](../HLR/INTEROP.IMPORT.md)).
