---
version: 1
status: draft
title: Adopting a project's rules
relationships:
  verify:
  - UC-CHECK.RULES-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Steps:**

1. Main flow, step 1: create a project. Expect the default rules, each blocking or not as its default says.
2. Main flow, steps 2 and 3: turn two rules off, set the lists of vague terms and escape clauses and the longest title, and submit the change set. Expect the checks unchanged until the change set is approved and accepted, and following the new settings after.
3. Main flow, steps 4 and 5: mark the rule against cycles of derivation blocking, in a change set that is accepted, then open a pull request that brings in such a cycle. Expect its check failed, naming the cycle.
