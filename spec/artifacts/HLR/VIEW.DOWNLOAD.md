---
version: 1
status: draft
title: PDF downloaded from a client
coverage:
  refine:
  - UC-VIEW.DOWNLOAD-01: Show a reader downloading the PDF of the specification that they read, and learning whether it is as new as its sources.
  deriveReqt:
  - FRE-VIEW.PDFSENT-01: Settle that the user gets the PDF as it was built, and who may have it.
  - FRE-VIEW.PDFAGE-01: Tell how old the PDF is, and whether the sources have changed since.
  - FRE-VIEW.PDFNONE-01: Settle what a user finds where there is no PDF, or not yet a whole one.
---

WHEN a human user requests the PDF of the specification that a client displays, reqman shall give them the PDF that was last built from the sources of that specification.

*Rationale:* the stakeholder misses a link that downloads the PDF. The document is what a user takes along, prints, or sends to somebody who has no client, and they look for it where they read and edit the specification.
