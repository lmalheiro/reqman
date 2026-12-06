---
version: 1
status: draft
title: Taking in a test run
relationships:
  verify:
  - FRE-TEST.RUNREC-01
  - FRE-TEST.CASERESULT-01
  - FRE-TEST.OUTDATED-01
  - FRE-TEST.LINE-01
  - SDS-TEST.RUNS-01
  - FDS-TEST.INGEST-01
coverage:
  satisfy:
  - IMP
---

**Method:** surfaces, for `reqman results`; API.

**Setup:** a repository whose tests cite test cases by their names, and by markers in the lines just above their definitions, one of them above another test's definition.

**Steps:**

1. Submit a JUnit XML report holding a passed, a failed, a skipped and an erring test, and the same results in reqman's JSON format. Expect each run recorded with its revision, branch, time and submitter, and each test's result, the error as a failure, with the failure messages ([FRE-TEST.RUNREC-01](../FRE/TEST.RUNREC.md), [SDS-TEST.RUNS-01](../SDS/TEST.RUNS.md)).
2. Expect each test given the test cases that it cites, and the marker above another test's definition given to that test alone ([FDS-TEST.INGEST-01](../FDS/TEST.INGEST.md)).
3. Submit runs in which a test case is cited by a failed and a passed test; by passed tests only; by a skipped test only; and by none. Expect it failed, passed, not run and not run ([FRE-TEST.CASERESULT-01](../FRE/TEST.CASERESULT.md)).
4. Submit a run with a test that cites a superseded version of a test case. Expect its result shown with the test case, marked as obtained for the earlier version, and left out of the test case's result ([FRE-TEST.OUTDATED-01](../FRE/TEST.OUTDATED.md)).
5. Submit a run on the main line, then a later one on another branch. Expect the main line's run as the latest; choose the other branch, and expect its run ([FRE-TEST.LINE-01](../FRE/TEST.LINE.md)).
6. Give a test case a new version, without a new run. Expect its result derived again, and no stored row of a run changed ([SDS-TEST.RUNS-01](../SDS/TEST.RUNS.md), [FDS-TEST.INGEST-01](../FDS/TEST.INGEST.md)).
