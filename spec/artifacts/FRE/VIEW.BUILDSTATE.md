---
version: 1
status: draft
title: Progress of a build of the PDF
relationships:
  deriveReqt:
  - HLR-VIEW.BUILD-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHILE reqman builds the PDF of a specification, reqman shall show in each client that displays the specification how far the build has come.

Once the build has ended, each client shows, without a request of its user, the new PDF with its time ([FRE-VIEW.PDFAGE-01](VIEW.PDFAGE.md)), or why there is none ([FRE-VIEW.BUILDFAIL-01](VIEW.BUILDFAIL.md)).

*Rationale:* a build takes minutes where the specification is large. A user who sees nothing advance takes it for one that hangs. Somebody else who reads the specification learns that the PDF which they are offered is about to change.
