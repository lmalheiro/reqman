---
version: 1
status: draft
title: Adopt a project's rules
relationships:
  refine:
  - HLR-CHECK.RULES-01
coverage:
  verify:
  - TC
---

A project's maintainer adopts the rules against which reqman checks the project's specification.

**Actors:** a maintainer, a human user; the project's reviewers.

**Main flow:**

1. The maintainer creates a project. reqman gives it the default relationship and writing rules, each blocking or not as the defaults mark it.
2. The maintainer turns off the rules the project does not want, and sets the lists of vague terms and escape clauses, and the longest title.
3. The maintainer submits these settings in a change set, which the project's reviewers approve.
4. Later, the project decides that no cycle of derivation may merge. The maintainer marks that rule blocking, in a new change set.
5. From then on, a change that brings in such a cycle fails its check in continuous integration ([UC-CHECK.CI-01](CHECK.CI.md)).

**Outcome:** the project's rules are adopted, kept in its history, and enforced.
