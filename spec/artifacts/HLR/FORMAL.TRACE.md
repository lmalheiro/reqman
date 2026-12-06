---
version: 1
status: draft
title: Properties linked to requirements
coverage:
  refine:
  - UC-FORMAL.FORMALISE-01: Show the user linking each property or theorem to the requirements it states formally.
  deriveReqt:
  - FRE-FORMAL.LINK-01: Specify how a property or a theorem declares the artifacts it formalises, for instance by a marker beside it in the formal text, as code does (HLR-CODE.TRACE-01).
  - FRE-FORMAL.UNLINKED-01: Report each property or theorem that formalises no artifact.
---

reqman shall link each property of a formal model, and each theorem of a proof, to the artifacts that it formalises.

A property or a theorem formalises an artifact when it states, in a formal language, what the artifact states in prose.

*Rationale:* the link says which requirements a model check or a proof verifies, so that a failed check names the requirements it leaves unverified ([HLR-FORMAL.CHECK-01](FORMAL.CHECK.md)), and a change to a requirement reaches the models and proofs that formalise it ([HLR-IMPACT.SUSPECT-01](IMPACT.SUSPECT.md)).
