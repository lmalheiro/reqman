---
version: 1
status: draft
title: Running the formal checks
relationships:
  verify:
  - FRE-FORMAL.AFFECTED-01
  - FRE-FORMAL.TIMEOUT-01
  - FRE-FORMAL.FAILURE-01
  - FDS-FORMAL.RUN-01
coverage:
  satisfy:
  - IMP
---

**Method:** surfaces, for `reqman check`.

**Steps:**

1. Check a change to the model's file, one to a file of the module under proof, and one to another file. Expect the model's check run for the first, the proof's for the second, and none for the third ([FRE-FORMAL.AFFECTED-01](../FRE/FORMAL.AFFECTED.md), [FDS-FORMAL.RUN-01](../FDS/FORMAL.RUN.md)).
2. Check a model whose checker runs past the project's time limit. Expect it stopped, with no process of its group left, and reported as failed by time-out ([FRE-FORMAL.TIMEOUT-01](../FRE/FORMAL.TIMEOUT.md)).
3. Check a model that breaks a property, and a proof that fails. Expect each property or theorem that failed reported, with the artifacts it formalises and the checker's output ([FRE-FORMAL.FAILURE-01](../FRE/FORMAL.FAILURE.md)).
