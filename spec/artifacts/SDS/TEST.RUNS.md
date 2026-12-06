---
version: 1
status: draft
title: Test runs in the store
relationships:
  satisfy:
  - ADR-TEST.REPORTS-01
  trace:
  - SDS-MODEL.STORE-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A test run is a record of the store ([ADR-TEST.REPORTS-01](../ADR/TEST.REPORTS.md)), kept in these tables, with a format of reqman's own for the runners that write no JUnit XML.

**Elements:**

- `test_runs`: the project, the revision tested, its branch, the time of the run, the user or the continuous integration that submitted it, and whether it was carried out by hand ([FRE-TEST.RUNREC-01](../FRE/TEST.RUNREC.md), [FRE-TEST.MANUAL-01](../FRE/TEST.MANUAL.md)).
- `test_results`: one row per test of a run, with its name, its result, passed, failed or skipped, and the failure message of a failed test.
- `test_citations`: one row per artifact version that a test of the run cites, by its name or by a marker, at the revision of the run.
- reqman's JSON format of test reports: a list of tests, each with its name, its file, its result and its message.

**Invariants:** rows are added and never changed. Every result shown for a test case, an artifact or a run is computed when it is read ([FDS-TEST.INGEST-01](../FDS/TEST.INGEST.md)).
