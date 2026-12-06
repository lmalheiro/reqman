---
version: 1
status: draft
title: Axioms stated by artifacts
relationships:
  deriveReqt:
  - HLR-FORMAL.AXIOMS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall count an axiom as stated by each artifact that declares the axiom's name, as the formal text writes it.

*Rationale:* an axiom stands for behaviour that someone stated by hand. The artifact that declares it is where a human accepts that behaviour, and an accepted artifact changes only with a human's approval ([HLR-AGENT.APPROVAL-01](../HLR/AGENT.APPROVAL.md)).
