---
version: 1
status: draft
title: Formal text versioned
relationships:
  deriveReqt:
  - HLR-FORMAL.ARTIFACT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall count a change to the formal text of a formal model or a proof as an alteration of the model's or the proof's artifact.

*Rationale:* the artifact then takes its next version ([HLR-MODEL.VERSION-01](../HLR/MODEL.VERSION.md)), and its dependents become suspect ([HLR-IMPACT.SUSPECT-01](../HLR/IMPACT.SUSPECT.md)), as when a requirement's text changes.
