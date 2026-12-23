---
version: 1
status: draft
title: What the changes are counted from
relationships:
  deriveReqt:
  - HLR-COLLAB.DIGEST-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHILE a client marks the changes of a project that are not accepted yet, reqman shall display in that client the two states that it compares: the accepted state that it counts the changes from, and the draft that holds them.

*Rationale:* the marks of new and altered artifacts, the versions that edits make and the dependents that may have to follow are all differences between two states. An author who does not see which two cannot tell a surprising mark from a comparison with another state than the one meant, such as a main line that has moved on since the draft left it, or another branch.
