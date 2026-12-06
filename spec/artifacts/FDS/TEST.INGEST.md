---
version: 1
status: draft
title: Taking in a test run
relationships:
  satisfy:
  - ADR-TEST.REPORTS-01
  trace:
  - SDS-TEST.RUNS-01
  - FDS-CODE.SCAN-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The command `reqman results` takes a run's test reports to the service, which derives the results of test cases when they are read ([ADR-TEST.REPORTS-01](../ADR/TEST.REPORTS.md)).

**Steps:**

1. The command reads the reports, in JUnit XML or in reqman's JSON format. It counts an error as a failure, and keeps each failure's message.
2. It scans the working copy, at the revision tested, for citations ([FDS-CODE.SCAN-02](CODE.SCAN.md)), and gives each test the artifact versions that it cites: by its name, in the project's form, or by a marker in the lines just above the test's definition, with no other test's name between the two.
3. It sends the run, its results and its citations through the API, with the revision, the branch and the time.
4. On reading, the service takes the latest run of the main line, or of the branch that the user chose ([FRE-TEST.LINE-01](../FRE/TEST.LINE.md)), and derives: each test case's result, failed if a test that cites its current version failed, passed if one passed and none failed, and not run otherwise ([FRE-TEST.CASERESULT-01](../FRE/TEST.CASERESULT.md)); the results of tests that cite an earlier version, marked as obtained for it ([FRE-TEST.OUTDATED-01](../FRE/TEST.OUTDATED.md)); and each verified artifact's combined result, failed if one of its test cases or tests failed, passed if all passed, and incomplete otherwise ([FRE-TEST.ROLLUP-01](../FRE/TEST.ROLLUP.md)).
5. A user records the test cases carried out by hand as a run of its own, with the revision tested and the result of each test case.
