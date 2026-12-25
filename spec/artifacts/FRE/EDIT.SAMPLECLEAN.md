---
version: 1
status: draft
title: Sample without breaches
relationships:
  deriveReqt:
  - HLR-EDIT.SAMPLE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman starts a specification, reqman shall write a sample that breaches no model rule.

reqman's check finds no breach in the new specification. It reports as unmet the obligations that code meets, which fail no check. LaTeX builds the document without an error.

*Rationale:* a sample that breaches a rule teaches the breach. Started from one that breaches none, the author's first breach is their own, and they find it.
