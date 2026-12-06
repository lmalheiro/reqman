---
version: 1
status: draft
title: Time for a change to cross
relationships:
  deriveReqt:
  - HLR-INTEROP.SYNC-01
  - ADR-INTEROP.SYNC-01
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

WHILE the service holds a copy of a project's specification and can reach the project's repository, reqman shall carry each change accepted in one copy to the other within *S* seconds of its acceptance.

*S* is for the stakeholder to give.

*Rationale:* [HLR-INTEROP.SYNC-01](../HLR/INTEROP.SYNC.md) leaves this time to a derived requirement. The code host reports each push to the service ([ADR-INTEROP.SYNC-01](../ADR/INTEROP.SYNC.md)); when a report is lost, the interval at which the service fetches bounds the delay.
