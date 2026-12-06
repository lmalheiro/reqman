---
version: 2
status: draft
title: Types in use kept
relationships:
  deriveReqt:
  - HLR-MODEL.TYPES-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a change set removes an artifact type, or changes its prefix, and the project would hold an artifact of that type once the change set is accepted, THEN reqman shall reject the change set.
