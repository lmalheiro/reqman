---
version: 1
status: draft
title: Proofs on unaccepted axioms
coverage:
  deriveReqt:
  - FRE-FORMAL.AXIOMUSE-01: "Specify how reqman learns which axioms a proof rests on: from its check, through the theorems it uses, without the axioms of the proof assistant's own logic."
  - FRE-FORMAL.AXIOMDECL-01: Specify how an artifact states an axiom, for instance by naming the axiom as the formal text names it.
  - FRE-FORMAL.AXIOMRULE-01: "Settle the question the high-level requirement leaves open: a proof that rests on an unaccepted axiom breaches a rule that blocks a change by default, which a project may make non-blocking."
---

WHEN a user requests the checks of a project's specification, reqman shall report every proof that rests on an axiom which no accepted or implemented artifact of the specification states.

A proof rests on an axiom when its check uses the axiom, directly or through the theorems it uses; the axioms of the proof assistant's own logic do not count.

*Rationale:* the SymCrypt report warns that agents writing proofs still try to cheat, with unsound assumptions or weakened goals ([the Charon and Aeneas appendix](../../sections/rust-verification-with-charon-and-aeneas.md)). A proof assistant takes an axiom as true without proof, so a proof is only as sound as the axioms it rests on, and an axiom that nobody accepted may be false. Accepted axioms change only with a human user's approval ([HLR-AGENT.APPROVAL-01](AGENT.APPROVAL.md)); this report shows the proofs that rest on any other. Whether such a proof also fails the change's check in continuous integration, as a breach of a blocking rule does ([HLR-CHECK.CI-01](CHECK.CI.md)), is for the derived requirements to settle.
