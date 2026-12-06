---
version: 2
status: draft
title: Tracing an artifact's history
relationships:
  verify:
  - UC-MODEL.HISTORY-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** the sample project, with an artifact created by an accepted change set and altered by two more, the three written by a human user, by an agent acting for that user, and by another human user; and a section altered by two.

**Steps:**

1. Main flow, steps 1 and 2: request the artifact's history. Expect its three versions, the latest first, each with its change set, the change set's author, the human user for whom the agent acted, and the time of acceptance.
2. Main flow, step 3: request the differences between the first and the third versions. Expect each passage that one holds and the other does not, at its place.
3. Main flow, step 4: open the change set of the second version. Expect its description and the other artifacts that it altered.
4. Main flow, step 5: request the first version. Expect the artifact as it then read.
5. Alternative flow at step 1: request the history of the section. Expect its earlier states, listed as the versions are.
