---
version: 1
status: draft
title: One artifact per type and SUBID
relationships:
  deriveReqt:
  - HLR-MODEL.ARTIFACT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a change set would give two artifacts of a project the same type prefix and SUBID, whatever their versions, THEN reqman shall reject the change set.

*Rationale:* an artifact keeps its type prefix and SUBID from one version to the next ([HLR-MODEL.VERSION-01](../HLR/MODEL.VERSION.md)). Two artifacts that shared them would make a version ambiguous, and a citation could not tell which of the two it names.
