---
version: 1
status: draft
title: What a test run records
relationships:
  deriveReqt:
  - HLR-TEST.RESULTS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall record with each run of the governed system's tests the revision of the source code tested, its branch, the time of the run, the user or the continuous integration that submitted it, and each test's result (passed, failed or skipped), with the failure message of each failed test.
