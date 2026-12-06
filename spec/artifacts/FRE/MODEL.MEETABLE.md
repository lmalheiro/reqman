---
version: 2
status: draft
title: Obligations that can be met
relationships:
  deriveReqt:
  - HLR-MODEL.COVERAGE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a change set declares a coverage obligation whose relationship kind is none of those of [HLR-MODEL.RELATIONS-01](../HLR/MODEL.RELATIONS.md), or whose artifact type the project does not declare, THEN reqman shall reject the change set.

*Rationale:* no relationship could ever meet such an obligation. The predecessor accepts one, and reports a gap that never closes.
