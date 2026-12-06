---
version: 1
status: draft
title: Altered copies take versions
relationships:
  deriveReqt:
  - HLR-IMPACT.COPIES-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman applies an alteration of an artifact to its copies, reqman shall give each copy its next version within the same change set.

*Rationale:* a copy's text changes as its master's does, and its readers need to know it as much ([HLR-MODEL.VERSION-01](../HLR/MODEL.VERSION.md)).
