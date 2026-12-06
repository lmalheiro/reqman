---
version: 2
status: draft
title: Reviewing suspect dependents
relationships:
  verify:
  - UC-IMPACT.REVIEW-02
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** the sample project, after the acceptance of a change set that alters an artifact whose direct dependents are a draft artifact and three accepted ones, each with dependents of its own.

**Steps:**

1. Main flow, steps 1 and 2: as the human user, list the suspect dependents and read each one's alteration. Expect the altered artifact's versions before and after, and the differences between them.
2. Main flow, step 3: review the draft dependent and two of the accepted ones as still holding. Expect none of the three suspect.
3. Main flow, step 4: revise the third accepted dependent in a change set, with a review that names it, and have the change set accepted. Expect that dependent no longer suspect, and its own dependents suspect.
4. Main flow, step 5: review each remaining suspect artifact, a step further down at a time. Expect no artifact suspect at the end.
5. Alternative flow at step 1, from the setup again: as the agent, review the draft dependent and two of the accepted ones as still holding. Expect the draft one no longer suspect, and the other two reviews waiting for approval; as the human user, list them, and approve one and reject the other at once. Expect the first dependent no longer suspect, and the second still suspect.
6. Alternative flow at step 4: as the agent, attach to the third accepted dependent a change set that revises it. Expect it shown with the dependent; accept it, and expect the review of the dependent recorded, and the dependent's own dependents suspect.
