---
version: 1
status: draft
title: No file overwritten
relationships:
  deriveReqt:
  - HLR-EDIT.NEWSPEC-02
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a file that starting a specification would write exists already, THEN reqman shall refuse to start the specification, naming that file.

reqman then writes none of the specification's files, and makes no repository.

*Rationale:* a directory may hold files of the same names, such as the chapters of an earlier document. A user who starts a specification there must not lose them.
