---
version: 2
status: draft
title: Settling a conflict
relationships:
  verify:
  - UC-CONFLICT.SETTLE-02
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** the sample project, with two artifacts whose ranges of `latency` share no value, and two artifacts C and D that cannot both be met.

**Steps:**

1. Main flow, step 1: as a human user, record a conflict between C and D in a change set, and have it accepted. Expect an open conflict, shown on both artifacts.
2. Main flow, steps 2 and 3: record a resolution that names a change set altering D, then accept the change set. Expect the conflict open until the acceptance, and closed after.
3. Alternative flow, candidate from the checks: request the checks. Expect the pair of ranges as a candidate conflict, with the parameter and both ranges; confirm it as a human user, and expect an open conflict, shown on both artifacts.
4. Alternative flow, agent's report: as an agent, report a candidate with the statements it finds incompatible. Expect it a candidate until a human user decides on it.
5. Alternative flow, dismissal: dismiss a candidate. Expect it not reported again until one of its artifacts takes a new version.
6. Alternative flow at step 2: record a decision that keeps both artifacts, with its reasons. Expect the conflict closed.
