---
version: 1
status: draft
title: Closed when its fix is accepted
relationships:
  deriveReqt:
  - HLR-CONFLICT.RECORD-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF the resolution of a conflict names a change set that is not yet accepted, THEN reqman shall keep the conflict open until that change set is accepted.

*Rationale:* until the change set is accepted, the conflict is still in the specification; and the change set may yet be rejected.
