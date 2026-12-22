---
version: 1
status: draft
title: JUnit XML reports, results on read
relationships:
  satisfy:
  - HLR-TEST.RESULTS-01
  - FRE-TEST.RUNREC-01
  - FRE-TEST.CASERESULT-01
  - FRE-TEST.OUTDATED-01
  - FRE-TEST.MANUAL-01
  - FRE-TEST.HISTORY-01
  - FRE-TEST.LINE-01
  - FRE-TEST.ROLLUP-01
  - FRE-TEST.DETAIL-01
  - FRE-TEST.FAILLIST-01
  trace:
  - ADR-CODE.CITATIONS-03
  - ADR-MODEL.RECORDS-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:**

- A run reaches reqman through a command of the reqman program, which continuous integration or a user runs with the run's test reports, the revision tested and its branch, and which sends them through the API ([ADR-AGENT.PROTOCOL-01](AGENT.PROTOCOL.md)). reqman reads test reports in the JUnit XML format, which test runners for most languages write, cargo-nextest for Rust among them, and in a JSON format of its own for runners that write none.
- A run records the revision tested, its branch, the time of the run, the user or the continuous integration that submitted it, and each test's result, passed, failed or skipped, with the failure message of each failed test ([FRE-TEST.RUNREC-01](../FRE/TEST.RUNREC.md)). A user records the result of a test case carried out by hand as a run of its own, with the revision tested ([FRE-TEST.MANUAL-01](../FRE/TEST.MANUAL.md)).
- A test belongs to the test cases that it cites, by its name or by a marker ([ADR-CODE.CITATIONS-03](CODE.CITATIONS.md)), at the revision of the run.
- Results are derived when they are read. A test case's result in a run is failed if a test that cites its current version failed, passed if one passed and none failed, and not run otherwise ([FRE-TEST.CASERESULT-01](../FRE/TEST.CASERESULT.md)). A test that cites an earlier version shows its result with the test case, marked as obtained for that version ([FRE-TEST.OUTDATED-01](../FRE/TEST.OUTDATED.md)). An artifact that test cases verify, or to which tests link directly, shows a result combined from theirs ([FRE-TEST.ROLLUP-01](../FRE/TEST.ROLLUP.md)). The latest run is the latest on the main line that the project file names, or on a branch that the user chooses ([FRE-TEST.LINE-01](../FRE/TEST.LINE.md)).
- A test case shows each test that cites it, with its latest result, the failure message of a failed test, and the revision and time of the run ([FRE-TEST.DETAIL-01](../FRE/TEST.DETAIL.md)), and lists its result in each run, the latest first ([FRE-TEST.HISTORY-01](../FRE/TEST.HISTORY.md)). The checks list the test cases, not deprecated, whose latest result is failed or not run ([FRE-TEST.FAILLIST-01](../FRE/TEST.FAILLIST.md)).
- Runs are records, kept in the store ([ADR-MODEL.RECORDS-01](MODEL.RECORDS.md)).

**Context:** the note of [HLR-TEST.RESULTS-01](../HLR/TEST.RESULTS.md) asks how the results of a run reach reqman, from continuous integration and from a workstation, and which formats reqman reads; [HLR-TEST.STATUS-01](../HLR/TEST.STATUS.md) shows them.

**Alternatives:**

- Results fetched from the API of each continuous integration system: no step to add to a project's pipeline, but one adapter per system, and the runs of a workstation would not reach reqman.
- Results kept in the repository: versioned with the code, but runs are many and large, and come from every branch.

**Consequences:** JUnit XML has no single schema; reqman reads what the runners share, suites and test cases with their failures, errors and skips, and counts an error as a failure. Results need the service's store, so the bootstrap release, whose specifications live in their repositories only, shows none ([Open Questions](../../sections/introduction.open-questions.md)).
