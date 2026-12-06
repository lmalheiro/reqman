---
version: 1
status: draft
title: Failed move changes nothing
relationships:
  deriveReqt:
  - HLR-SCOPE.MIGRATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF reqman cannot carry an element of a project into a later release, THEN reqman shall abandon the move, leaving the project unchanged in the earlier release, and name the element it could not carry.

*Rationale:* a move that failed halfway would leave the project in neither release. Abandoned whole, it leaves the project's users at work in the earlier release while the defect is fixed.
