---
version: 1
status: draft
title: Every API operation tested
relationships:
  deriveReqt:
  - HLR-TEST.API-01
  - ADR-TEST.TOOLS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

IF, after a change to reqman's repository, an operation that the description of reqman's API lists is called by none of reqman's automated tests, THEN the reqman development project shall fail the change's check in continuous integration.

*Rationale:* [HLR-TEST.API-01](../HLR/TEST.API.md) verifies each operation with automated tests. The description of the API lists every operation ([REQ-ARCH.API-01](ARCH.API.md)), so continuous integration can find those that no test calls ([ADR-TEST.TOOLS-01](../ADR/TEST.TOOLS.md)).
