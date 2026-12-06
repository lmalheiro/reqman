---
version: 1
status: draft
title: Roles at relationship ends
relationships:
  deriveReqt:
  - HLR-CHECK.STRUCTURE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user requests the checks of a project's specification, reqman shall report each relationship whose source or target has a role that the project's relationship rules do not allow at that end for the relationship's kind.

An artifact has the role of its type ([FRE-MODEL.TYPEROLE-01](MODEL.TYPEROLE.md)).

*Rationale:* by default, the rules allow the roles that the [table of relationship kinds](../../sections/introduction.the-refinement-model.md) gives: a satisfy relationship, for instance, runs from a decision or a design to a requirement.
