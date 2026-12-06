---
version: 1
status: draft
title: Removed interface artifacts
relationships:
  deriveReqt:
  - HLR-MODULE.UPGRADE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF the later release removes from its interface an artifact that the project references, THEN reqman shall keep the change set that moves the dependency unaccepted until the project's references to that artifact are removed.
