---
version: 1
status: draft
title: Axioms a proof rests on
relationships:
  deriveReqt:
  - HLR-FORMAL.AXIOMS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall take the axioms that a proof rests on from the proof's check, as the proof assistant reports them, including those that the proof rests on through the theorems it uses, and leaving out the axioms of the proof assistant's own logic.

*Rationale:* Lean, for instance, reports the axioms on which a theorem depends. Its own, such as propositional extensionality, belong to the logic that every Lean proof trusts.
