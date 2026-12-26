---
version: 1
status: draft
title: Error that ends a build of the PDF
relationships:
  deriveReqt:
  - HLR-VIEW.BUILD-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF LaTeX stops at an error during a build of the PDF, THEN reqman shall show the message of the error with the artifact, or else the section, whose source LaTeX was reading.

Where that source belongs to no artifact and to no section, as in the preamble, reqman names the file and the line instead. A client then goes on offering the PDF of the last build ([FRE-VIEW.BUILDKEEP-01](VIEW.BUILDKEEP.md)).

*Rationale:* LaTeX writes its message among thousands of lines, with the line of a file. An author who edits in a client knows a text by its artifact or its section, and mends it there.
