---
version: 1
status: draft
title: Unaccepted axioms block
relationships:
  deriveReqt:
  - HLR-FORMAL.AXIOMS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall provide a default rule, blocking a change by default, that a proof breaches when it rests on an axiom that no accepted or implemented artifact of the specification states.

*Rationale:* agents still try unsound assumptions to make a proof go through ([the Charon and Aeneas appendix](../../sections/rust-verification-with-charon-and-aeneas.md)). A project may make the rule non-blocking ([FRE-CHECK.ADOPT-01](CHECK.ADOPT.md)).
