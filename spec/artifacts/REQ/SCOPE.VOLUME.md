---
version: 1
status: draft
title: Check time at agent volume
relationships:
  deriveReqt:
  - HLR-SCOPE.RAC-01
  - ADR-CHECK.CI-02
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

WHEN reqman checks in continuous integration a change of up to *C* artifacts and *L* lines of source code to a specification of up to *A* artifacts, reqman shall report the check's result within *K* seconds.

*A*, *C*, *L* and *K*, and the machine on which the check is timed, are for the stakeholder to give.

*Rationale:* the volume of [HLR-SCOPE.RAC-01](../HLR/SCOPE.RAC.md) shows first in continuous integration, where every change that an agent makes is checked ([ADR-CHECK.CI-02](../ADR/CHECK.CI.md)). A check slower than the agents who write the changes would hold back the work it is meant to keep safe.
