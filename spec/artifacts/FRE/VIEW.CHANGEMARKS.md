---
version: 1
status: draft
title: Changes marked on the graph
relationships:
  deriveReqt:
  - HLR-COLLAB.DIGEST-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHILE a project holds changes that are not accepted yet, reqman shall mark on a graph each artifact that they add, each whose title or body they alter, each whose status, relationships or obligations alone they change, each that they would make suspect, and each that breaches a rule.

*Rationale:* [HLR-COLLAB.DIGEST-01](../HLR/COLLAB.DIGEST.md) has a change set reviewed artifact by artifact. On the graph, its author and its reviewer see where in the specification it lies, and whether the dependents of what it alters have been looked after.
