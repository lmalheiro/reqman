---
version: 1
status: draft
title: Following a project's test results
relationships:
  verify:
  - UC-TEST.RESULTS-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance, with a repository in the fixtures whose tests cite the sample project's test cases.

**Steps:**

1. Main flow, steps 1 to 3: submit the results of a run on the main line, in which one test fails. Expect each test's result recorded against the test cases that it cites, with the revision tested.
2. Main flow, step 4: request the project's graph. Expect each test case marked passed, failed or not run, and each verified requirement with its combined result.
3. Main flow, steps 5 and 6: request the checks, then the failed test case. Expect the test cases failed or not run listed, then each test of the failed one with its result and failure message, and the run's revision and time.
4. Main flow, step 7: submit a later run in which every test passes. Expect the test case and the requirements it verifies passed.
5. Alternative flow at step 3: submit a run with a test that cites a superseded version of its test case. Expect its result shown as obtained for the earlier version, and the citation reported by the checks.
6. Alternative flow at step 4: as a tester, record the result of a test case carried out by hand, with the revision tested. Expect it shown with the test case.
7. Alternative flow at step 6: request the history of the failed test case. Expect its result in each earlier run, the latest first.
8. Alternative flow at step 7: as an agent, request the failed test case. Expect its results with it.
