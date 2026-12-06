---
version: 1
status: draft
title: Parameter values in the text
relationships:
  deriveReqt:
  - HLR-MODEL.PARAMETER-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman displays an artifact whose body refers to a parameter, reqman shall display, at the place of the reference, the range that the artifact allows for the parameter.

*Rationale:* the figure that a reader sees in the prose is then the parameter's own, and cannot drift from the range that [HLR-CONFLICT.PARAMETER-01](../HLR/CONFLICT.PARAMETER.md) compares.
