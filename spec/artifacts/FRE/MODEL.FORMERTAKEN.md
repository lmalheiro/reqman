---
version: 1
status: draft
title: Former keys stay reserved
relationships:
  deriveReqt:
  - HLR-EDIT.RENAME-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a change set leaves a key that an artifact keeps as a former key to an artifact as its key, or to another artifact as a former key, THEN reqman shall reject the change set.

*Rationale:* a citation, an address or a review written before the rename names the former key, which would then name two artifacts. A former key therefore stays its artifact's, as a key does ([FRE-MODEL.UNIQUE-01](MODEL.UNIQUE.md)).
