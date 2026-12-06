---
version: 1
status: draft
title: Scenarios cite their test cases
relationships:
  deriveReqt:
  - HLR-TEST.ACCEPT-01
  - ADR-TEST.TOOLS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The reqman development project shall tag each behaviour-driven scenario with the identifier of the test case that the scenario carries out.

*Rationale:* in [HLR-TEST.ACCEPT-01](../HLR/TEST.ACCEPT.md), each scenario carries out a test case that verifies its use case. The tag is a citation, which reqman's scan finds ([ADR-CODE.CITATIONS-02](../ADR/CODE.CITATIONS.md)), so that the scenario's result reaches its test case; Cucumber's tags carry it ([ADR-TEST.TOOLS-01](../ADR/TEST.TOOLS.md)).
