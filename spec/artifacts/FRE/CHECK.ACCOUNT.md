---
version: 1
status: draft
title: Entries of unaccounted artifacts
relationships:
  deriveReqt:
  - HLR-CHECK.UNACCOUNTED-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman reports the unaccounted artifacts of a specification, reqman shall give each with its type, or its prefix if the project declares no type for it, and the narrative section that holds it.

An artifact whose prefix names no declared type counts as of a non-terminal type: it is unaccounted when it declares neither a coverage obligation nor a terminal marker.

*Rationale:* counting the undeclared type as non-terminal errs towards reporting. A type is terminal only if the project declares it so.
