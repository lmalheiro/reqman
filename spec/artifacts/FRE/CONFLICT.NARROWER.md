---
version: 1
status: draft
title: Ranges within the ancestor's
relationships:
  deriveReqt:
  - HLR-CONFLICT.DERIVED-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF an artifact allows values of a parameter outside the range that its nearest ancestor for the parameter allows, THEN reqman shall report the pair as a candidate conflict, with the parameter and both ranges.

An artifact's nearest ancestor for a parameter is, on each chain of deriveReqt relationships up from the artifact, the first artifact that states a range of that parameter.

*Rationale:* an intermediate artifact that narrows the range is the one that its derived artifacts must keep within. Its own departure from the ranges above it is reported against it.
