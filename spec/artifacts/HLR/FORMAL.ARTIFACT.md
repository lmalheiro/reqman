---
version: 1
status: draft
title: Formal models and proofs
coverage:
  refine:
  - UC-FORMAL.FORMALISE-01: "Show a user, helped by an agent, stating requirements formally: adding a model or a proof, linking its properties or theorems to the requirements, and running its check."
  deriveReqt:
  - FRE-FORMAL.VERSIONED-01: "Settle that the formal text of a model or a proof belongs to its artifact: a change to the text alters the artifact, which takes its next version."
  - FRE-FORMAL.STATEMENTS-01: List, for each model, the properties it states and, for each proof, the theorems it proves, by the names they bear in the formal text.
  satisfy:
  - ADR-FORMAL.LANGUAGES-01: "Choose the first formal languages and the tools that check them: for instance TLA+ with a model checker such as TLC or everystate, and Lean with Aeneas for proofs about Rust code (see the TLA+ appendix and the Charon and Aeneas appendix). Decide how a model or a proof is held as an artifact, and how further formal languages are added (compare ADR-CODE.PLUGINS-01)."
---

reqman shall let a user add formal models and proofs to a project's specification as artifacts.

*Rationale:* the stakeholder's answer: a specification may state formally, and have a tool check, what its requirements state in prose, as [the TLA+ appendix](../../sections/formal-verification-with-tla.md) and [the Charon and Aeneas appendix](../../sections/rust-verification-with-charon-and-aeneas.md) describe. As artifacts, models and proofs get identifiers, versions, reviews and history like any other. Once accepted, the statements of their properties and theorems change only with a human user's approval ([HLR-AGENT.APPROVAL-01](AGENT.APPROVAL.md)): the safeguard the SymCrypt team found it needs against agents that weaken a goal until its proof goes through. The axioms that proofs rest on are checked as well ([HLR-FORMAL.AXIOMS-01](FORMAL.AXIOMS.md)).
