---
version: 1
status: draft
title: Reason for a missing PDF
relationships:
  deriveReqt:
  - HLR-VIEW.DOWNLOAD-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF LaTeX has built no PDF of a specification, or has not finished the one at hand, THEN reqman shall show which of the two it is, in the place where a client offers the PDF.

A client offers no download meanwhile.

*Rationale:* LaTeX writes a PDF from its start to its end, for minutes where the specification is large, and nobody can read a part of one. A user who is told nothing looks for the fault in reqman.
