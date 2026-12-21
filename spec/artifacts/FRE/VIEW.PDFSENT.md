---
version: 1
status: draft
title: PDF given as it was built
relationships:
  deriveReqt:
  - HLR-VIEW.DOWNLOAD-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user downloads the PDF of a specification in a client, reqman shall give them the file that LaTeX built, unchanged and under its own name.

A client offers the download to whoever may read the specification ([FRE-TENANT.ROLES-01](TENANT.ROLES.md)), wherever in it they are.

*Rationale:* the PDF is the document as its authors laid it out, and its name tells which specification it holds.
