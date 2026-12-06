---
version: 1
status: draft
title: Failed test cases listed
relationships:
  deriveReqt:
  - HLR-TEST.STATUS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user requests the checks of a project's specification, reqman shall list each test case that is not deprecated and whose latest result is failed or not run, with that result.

*Rationale:* beside the open items ([FRE-CHECK.OPEN-01](CHECK.OPEN.md)), the checks then show in one place what is left to do.
