---
version: 1
status: draft
title: Results of cases and artifacts
relationships:
  verify:
  - FRE-TEST.ROLLUP-01
  - FRE-TEST.DETAIL-01
  - FRE-TEST.HISTORY-01
  - FRE-TEST.FAILLIST-01
  - FRE-TEST.MANUAL-01
coverage:
  satisfy:
  - IMP
---

**Method:** API.

**Setup:** a requirement verified by two test cases, and another whose identifier a test's name cites directly.

**Steps:**

1. Submit runs in which the two test cases are failed and passed, then both passed, then passed and not run. Expect the requirement failed, passed, then incomplete; and the other requirement with its test's result ([FRE-TEST.ROLLUP-01](../FRE/TEST.ROLLUP.md)).
2. Open a test case. Expect each test that cites it, with its latest result, the failure message of a failed one, and the revision and time of its run ([FRE-TEST.DETAIL-01](../FRE/TEST.DETAIL.md)).
3. Request a test case's history after three runs. Expect its result in each run, the latest first, with the revision and time ([FRE-TEST.HISTORY-01](../FRE/TEST.HISTORY.md)).
4. Request the checks. Expect each test case failed or not run, with its result, and none that is deprecated ([FRE-TEST.FAILLIST-01](../FRE/TEST.FAILLIST.md)).
5. Record a test case's result by hand, with a revision. Expect a run of its own, carried out by hand, and the test case's result from it ([FRE-TEST.MANUAL-01](../FRE/TEST.MANUAL.md)).
