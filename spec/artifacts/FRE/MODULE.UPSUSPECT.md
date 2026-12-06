---
version: 1
status: draft
title: Upgrade makes dependents suspect
relationships:
  deriveReqt:
  - HLR-MODULE.UPGRADE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN the change set that moves a project's dependency to another release is accepted, reqman shall mark as suspect each artifact that the move lists.

*Rationale:* the artifacts are then reviewed as after any change within the specification ([HLR-IMPACT.SUSPECT-01](../HLR/IMPACT.SUSPECT.md)).
