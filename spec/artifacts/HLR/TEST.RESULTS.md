---
version: 1
status: draft
title: Test results recorded
coverage:
  refine:
  - UC-TEST.RESULTS-01: Show continuous integration submitting the results of a run, and a developer finding the test cases that failed, and the requirements they verify.
  deriveReqt:
  - FRE-TEST.RUNREC-01: "Specify what reqman records of a run: the revision tested, its branch, the time, who submitted the run, and each test's result, with the failure message of a failed test."
  - FRE-TEST.CASERESULT-01: "Settle the result of a test case in a run, from those of the tests that cite its current version: failed, passed or not run."
  - FRE-TEST.OUTDATED-01: "Settle the case of a test that cites a superseded version of its test case: its result shows as obtained for the earlier version, and does not count."
  - FRE-TEST.MANUAL-01: Let a user record the result of a test case carried out by hand, so that projects whose tests are not all automated see all their results.
  - FRE-TEST.HISTORY-01: Keep the results of earlier runs, so that a user sees when a test case began to fail.
  satisfy:
  - ADR-TEST.REPORTS-01: Decide how the results of a run reach reqman, from continuous integration and from a workstation, and which formats of test report reqman reads, such as the JUnit XML format that many test runners write.
---

WHEN a user, or a project's continuous integration, submits the results of a run of the governed system's tests, reqman shall record each test's result against every test case to which the source code links that test.

The source code links a test to a test case as it links code to the artifacts that the code implements or verifies ([HLR-CODE.TRACE-01](CODE.TRACE.md)).

*Rationale:* the stakeholder's decision, for every project. A test case says how a requirement is to be verified; the results of its tests say whether the requirement holds in the code as it is. Projects already run their tests in continuous integration, where only those who read a run see its results.
