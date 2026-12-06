---
version: 1
status: draft
title: Tests of a test case shown
relationships:
  deriveReqt:
  - HLR-TEST.STATUS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user opens a test case, reqman shall show each test that cites it with its latest result, the failure message of a failed test, and the revision and time of the run.
