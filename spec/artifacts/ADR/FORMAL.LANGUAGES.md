---
version: 2
status: draft
title: TLA+ and Lean first, by extension
relationships:
  satisfy:
  - HLR-FORMAL.ARTIFACT-01
  - FRE-FORMAL.VERSIONED-01
  - FRE-FORMAL.STATEMENTS-01
  - FRE-FORMAL.LINK-01
  - FRE-FORMAL.UNLINKED-01
  trace:
  - ADR-CODE.PLUGINS-01
coverage:
  satisfy:
  - SDS
---

**Decision:**

- The first formal languages are TLA+, for models of designs, checked by everystate, which needs no Java, or by TLC where a project prefers it; and Lean, for proofs about Rust code that Charon extracts and Aeneas translates.
- A formal model or a proof is an artifact whose environment lists its formal files, kept beside the specification's sources: the modules and the configuration of a TLA+ model, or the Lean files of a proof. A change to one of them alters the artifact, which takes its next version ([FRE-FORMAL.VERSIONED-01](../FRE/FORMAL.VERSIONED.md)).
- A formal language comes as an extension, a WebAssembly component of the kind that [ADR-CODE.PLUGINS-01](CODE.PLUGINS.md) describes. It lists the properties that each model states, or the theorems that each proof proves, by their names in the formal text ([FRE-FORMAL.STATEMENTS-01](../FRE/FORMAL.STATEMENTS.md)). It reads the markers beside them, comments that name the artifacts they formalise, and links each property or theorem to those artifacts ([FRE-FORMAL.LINK-01](../FRE/FORMAL.LINK.md)). And it reads the output of the language's checker ([ADR-FORMAL.CHECKS-02](FORMAL.CHECKS.md)).
- The checks report each property, and each theorem that no other theorem uses, that formalises no artifact ([FRE-FORMAL.UNLINKED-01](../FRE/FORMAL.UNLINKED.md)).

**Context:** the note of [HLR-FORMAL.ARTIFACT-01](../HLR/FORMAL.ARTIFACT.md) asks for the first formal languages and their tools, how a model or a proof is held as an artifact, and how further languages are added. [The TLA+ appendix](../../sections/formal-verification-with-tla.md) and [the Charon and Aeneas appendix](../../sections/rust-verification-with-charon-and-aeneas.md) describe the candidates.

**Alternatives:**

- Apalache for TLA+: strongest on inductive invariants, but it needs Java and an SMT solver, and is not the reference checker.
- Verus or Creusot for proofs about Rust: contracts written into the Rust code, so the proofs live in the code, not among the artifacts, and an edit to a proof is an edit to the code.
- Formal text inside the body: nothing kept apart, but formal tools read files of their own, and LaTeX would read the text as its own.

**Consequences:** properties and theorems are not artifacts but named parts of one, linked as their markers say. Charon pins its compiler, so proofs about Rust code are checked in continuous integration with that compiler, apart from the code's own build.
