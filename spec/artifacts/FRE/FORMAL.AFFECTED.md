---
version: 1
status: draft
title: Checks a change runs
relationships:
  deriveReqt:
  - HLR-FORMAL.CHECK-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman checks a change in continuous integration, reqman shall run the check of every formal model and proof whose formal text the change alters, or whose code under proof it changes.

The code under proof of a proof is the source code from which the model that the proof reasons about is made, such as the Rust code that Aeneas translates ([the Charon and Aeneas appendix](../../sections/rust-verification-with-charon-and-aeneas.md)).

*Rationale:* the checks of large models and proofs take long, so a change runs those it can break.
