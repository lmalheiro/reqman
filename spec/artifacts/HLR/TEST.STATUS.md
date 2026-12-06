---
version: 1
status: draft
title: Test results shown
coverage:
  refine:
  - UC-TEST.RESULTS-01: Show a developer reading the results on the graph and in the checks, and opening a failed test case to see its tests.
  deriveReqt:
  - FRE-TEST.MARK-01: "Mark each test case on the graph with its latest result: passed, failed or not run."
  - FRE-TEST.ROLLUP-01: Show also, with each artifact that test cases verify or that tests are linked to directly, a result combined from theirs.
  - FRE-TEST.DETAIL-01: "Specify what an opened test case shows: each of its tests with its latest result, the failure message of a failed test, and the revision and time of the run."
  - FRE-TEST.LINE-01: "Settle which run is the latest: by default the latest on the branch that the project designates as its main line, or on another branch that a user chooses."
  - FRE-TEST.FAILLIST-01: List among the checks the test cases whose latest result is failed or not run.
  - FRE-TEST.DOCRESULTS-01: Publish with each test case its latest result, naming the run.
  - FRE-TEST.AGENTRESULTS-01: Return to an agent, with a test case or an artifact with a combined result, the results that a client shows for it.
---

reqman shall show, with each test case, the result of the latest run of the tests linked to it.

*Rationale:* the stakeholder's decision. Shown where the test case is read, the result tells whether the requirements that the test case verifies hold today, without leaving reqman.
