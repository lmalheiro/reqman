---
version: 2
status: draft
title: References to existing artifacts
relationships:
  deriveReqt:
  - HLR-MODEL.RELATIONS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a change set would leave a relationship, or a reference in a title, a body or a narrative section, whose target is neither an artifact of the project nor an interface artifact of a release on which the project depends, THEN reqman shall reject the change set.

*Rationale:* an artifact not yet written can be named only by a coverage obligation ([HLR-MODEL.COVERAGE-01](../HLR/MODEL.COVERAGE.md)), which records a plan. A relationship states a fact about two artifacts that exist, and a reference leads a reader to one; the model rules count both ([HLR-EDIT.VALIDATE-01](../HLR/EDIT.VALIDATE.md)). A change set that removes an artifact therefore also removes, or redirects, what still targets it.
