---
version: 2
status: draft
title: Renamed artifacts keep their keys
formerly:
  - FRE-MODEL.KEYFIXED
relationships:
  deriveReqt:
  - HLR-EDIT.RENAME-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a change set gives an artifact that the project already holds another type or SUBID, and the artifact does not keep its earlier key as a former key, THEN reqman shall reject the change set.

*Rationale:* the type's prefix and the SUBID are the artifact's key, on which its history, the reviews of it and its citations in code rest ([HLR-MODEL.HISTORY-01](../HLR/MODEL.HISTORY.md)). Kept with the artifact, the earlier key still leads to it, and tells a renamed artifact from one that was removed while another was added.
