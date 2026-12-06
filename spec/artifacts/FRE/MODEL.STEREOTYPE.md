---
version: 1
status: draft
title: Stereotype defaults to its type's
relationships:
  deriveReqt:
  - HLR-MODEL.ARTIFACT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall take as an artifact's stereotype the one that the artifact states, or, if it states none, the stereotype of its type.

*Rationale:* the predecessor records an artifact that states no stereotype as a plain requirement, whatever its type. This settles the override of [HLR-MODEL.ARTIFACT-01](../HLR/MODEL.ARTIFACT.md) the other way.
