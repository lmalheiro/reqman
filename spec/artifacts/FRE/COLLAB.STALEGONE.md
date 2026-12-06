---
version: 1
status: draft
title: References to removed artifacts
relationships:
  deriveReqt:
  - HLR-COLLAB.STALE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a change set references an artifact that a change set accepted since it was started has removed, THEN reqman shall keep the change set unaccepted until the reference is removed.
