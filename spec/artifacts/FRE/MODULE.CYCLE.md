---
version: 1
status: draft
title: Cycles through any release
relationships:
  deriveReqt:
  - HLR-MODULE.ACYCLIC-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a declared dependency would make a project's specification depend on any release of itself, THEN reqman shall reject the dependency, showing the chain of specifications and releases that closes the cycle.

*Rationale:* counted by project rather than by release, the dependencies form a hierarchy in which each specification can be released after those it depends on. A cycle through an earlier release would tie the project's interface to its own past.
