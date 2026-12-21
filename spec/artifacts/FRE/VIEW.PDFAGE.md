---
version: 1
status: draft
title: Age of the PDF
relationships:
  deriveReqt:
  - HLR-VIEW.DOWNLOAD-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHILE the PDF of a specification can be downloaded in a client, reqman shall show when the PDF was built, and whether a source of the specification has changed since.

*Rationale:* a client displays the sources as they are now ([FRE-INTEROP.NOTICED-01](INTEROP.NOTICED.md)), and a PDF holds what they were when LaTeX read them. Whoever sends a PDF on should know whether the two agree.
