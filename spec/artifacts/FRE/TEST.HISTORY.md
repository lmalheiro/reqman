---
version: 1
status: draft
title: Earlier runs kept
relationships:
  deriveReqt:
  - HLR-TEST.RESULTS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user requests the history of a test case's results, reqman shall list the test case's result in each run, the latest first, with each run's revision and time.

*Rationale:* the run in which a result changed points to the change that caused it.
