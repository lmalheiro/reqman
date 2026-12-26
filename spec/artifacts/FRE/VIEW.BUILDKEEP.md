---
version: 1
status: draft
title: PDF kept until the next is whole
relationships:
  deriveReqt:
  - HLR-VIEW.BUILD-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a build of the PDF ends without a whole PDF, THEN reqman shall leave the PDF of the last build as it was.

As long as a build is under way, a client offers the PDF of the last one, too.

*Rationale:* somebody may need the document while its author looks for an error. A PDF that is older than the sources, and is said to be so ([FRE-VIEW.PDFAGE-01](VIEW.PDFAGE.md)), serves them better than none.
