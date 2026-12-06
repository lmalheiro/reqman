---
version: 1
status: draft
title: Type and SUBID fixed
relationships:
  deriveReqt:
  - HLR-MODEL.IDENTIFIER-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a change set changes the type or the SUBID of an artifact that the project already holds, THEN reqman shall reject the change set.

*Rationale:* the type's prefix and the SUBID are the artifact's key, on which its history, the references to it and its citations in code rest ([HLR-MODEL.HISTORY-01](../HLR/MODEL.HISTORY.md)). To rename an artifact, an author adds a new one and deprecates the old.
