---
version: 1
status: draft
title: Disjoint ranges detected
relationships:
  deriveReqt:
  - HLR-CONFLICT.PARAMETER-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user requests the checks of a project's specification, or submits a change set that states a range of a parameter, reqman shall report as a candidate conflict each pair of artifacts, neither of them deprecated, whose ranges of the same parameter share no value, with the parameter and both ranges.

*Rationale:* detected on submission, a conflict reaches the change set's reviewers before it reaches the specification.
