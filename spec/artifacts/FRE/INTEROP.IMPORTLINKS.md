---
version: 1
status: draft
title: Externals and markers imported
relationships:
  deriveReqt:
  - HLR-INTEROP.IMPORT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman imports a specification written with `reqman.sty`, reqman shall also import the links that the predecessor keeps outside the document: those of its hand-written file of external links, and those that the implementation markers in the source code declare.
