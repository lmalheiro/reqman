---
version: 1
status: draft
title: Follow a project's test results
relationships:
  refine:
  - HLR-TEST.RESULTS-01
  - HLR-TEST.STATUS-01
coverage:
  verify:
  - TC
---

A project's continuous integration sends reqman the results of each run of the governed system's tests, and a developer follows them against the test cases and the requirements they verify.

**Actors:** the project's continuous integration; a developer, a human user.

**Preconditions:** the project's tests cite the test cases they carry out, by their names or by markers ([HLR-CODE.TRACE-01](../HLR/CODE.TRACE.md)).

**Main flow:**

1. A change reaches the project's main line, and continuous integration runs the governed system's tests.
2. Continuous integration submits the results of the run to reqman.
3. reqman records each test's result against the test cases that the test cites, with the revision tested.
4. The developer opens the project's graph. Each test case is marked passed, failed or not run, and each requirement that test cases verify shows a result combined from theirs.
5. The developer requests the checks, which list the test cases whose latest result is failed or not run.
6. The developer opens a failed test case. reqman shows each of its tests with its result and failure message, and the revision and time of the run.
7. The developer fixes the code. In the next run the tests pass, and the test case and the requirements it verifies show as passed.

**Alternative flows:**

- At step 3, a test cites a superseded version of its test case. reqman shows the test's result as obtained for the earlier version, and the checks report the citation.
- At step 4, a test case is carried out by hand. A tester records its result in reqman, with the revision tested.
- At step 6, the developer asks when the test case began to fail. reqman lists its result in each earlier run, the latest first.
- At step 7, a coding agent fixes the code instead. It requests the failed test case through the programmatic interface, and receives its results with it.

**Outcome:** the project's users and agents see which requirements the tests verify in the code as it is, and which they no longer do.
