---
version: 2
status: draft
title: Removal and deprecation reach
relationships:
  deriveReqt:
  - HLR-IMPACT.ANALYSIS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman lists the impact of a change set, or marks the dependents of what an accepted change set alters, reqman shall count the removal or the deprecation of an artifact as an alteration of it.

*Rationale:* a dependent of a removed or deprecated artifact has lost what it derives from, refines or is verified against. Its authors need to know, as much as when the artifact's text changes.
