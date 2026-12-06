---
version: 1
status: draft
title: Result of a test case
relationships:
  deriveReqt:
  - HLR-TEST.RESULTS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall take as the result of a test case in a run: failed if a test that cites the test case's current version failed; passed if at least one such test passed and none failed; and not run otherwise.

*Rationale:* a test case holds only if each of its tests does, so one failure fails it. A test case whose tests were all skipped, or that no test cites, verified nothing in the run.
