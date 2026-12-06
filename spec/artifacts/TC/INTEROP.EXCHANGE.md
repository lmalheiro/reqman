---
version: 1
status: draft
title: Exchanging with another tool
relationships:
  verify:
  - UC-INTEROP.EXCHANGE-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance, with a ReqIF file that a tool of the list *T* wrote back.

**Steps:**

1. Main flow, step 1: export the specification for the tool. Expect a ReqIF file, and what of each artifact it cannot carry reported.
2. Main flow, steps 2 and 3: import the file that the tool wrote back, with two artifacts altered. Expect each artifact matched to the one it left as, and the alterations as one change set.
3. Main flow, step 4: review and accept the change set. Expect the two artifacts at their next versions.
