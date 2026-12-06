---
version: 1
status: draft
title: Assessing a change's impact
relationships:
  verify:
  - UC-IMPACT.ASSESS-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** the sample project, with an accepted artifact whose dependents reach a depth of three, and source code that cites the artifact and dependents at each depth.

**Steps:**

1. Main flow, steps 1 to 3: open a change set that alters the artifact, and request its impact to a depth of two. Expect the dependents at depths one and two, each with a shortest chain from the artifact, and none at depth three.
2. Main flow, step 4: expect the citations of the artifact and of those dependents, each with its kind and the version it cites, and none of the dependents at depth three.
3. Main flow, step 5: submit the change set. Expect it submitted.
4. Alternative flow at step 1: request the impact of a change set that removes the artifact, and of one that deprecates it. Expect the dependents of step 1.
5. Alternative flow at step 5: narrow the change set to one alteration and request the impact again. Expect only that alteration's dependents.
