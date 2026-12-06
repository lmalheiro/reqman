---
version: 1
status: draft
title: Move to a later reqman release
relationships:
  refine:
  - HLR-SCOPE.MIGRATE-01
coverage:
  verify:
  - TC
---

A project's maintainer moves the project to a later release of reqman.

**Actor:** a maintainer of the project, a human user.

**Main flow:**

1. The maintainer requests the checks of the project's specification in the earlier release, and keeps their results.
2. The maintainer requests the move to the later release.
3. reqman carries the project into the later release: its artifacts with all their versions, its narrative sections with their earlier states, its change sets, its releases, and its other records ([FRE-SCOPE.CARRY-01](../FRE/SCOPE.CARRY.md)).
4. The maintainer requests the checks again, in the later release, and compares them with those of step 1: the same artifacts, history and results, apart from the results of rules that the later release adds.
5. The project's users go on working in the later release.

**Alternative flows:**

- At step 3, reqman cannot carry an element over. It abandons the move, leaving the project unchanged in the earlier release, and names the element ([FRE-SCOPE.ROLLBACK-01](../FRE/SCOPE.ROLLBACK.md)). The maintainer reports the defect, and the project's users go on working in the earlier release.

**Outcome:** the project works in the later release, with its whole specification and history.
