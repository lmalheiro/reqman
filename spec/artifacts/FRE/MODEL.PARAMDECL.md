---
version: 1
status: draft
title: Parameters, units and ranges
relationships:
  deriveReqt:
  - HLR-MODEL.PARAMETER-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall let a user declare each parameter of a project once, with its name and unit, and state the range that an artifact allows for it, in that unit, as a lower bound, an upper bound or both, each inclusive or exclusive.
