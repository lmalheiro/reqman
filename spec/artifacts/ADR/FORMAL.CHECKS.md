---
version: 2
status: draft
title: Formal checks run by the CI check
relationships:
  satisfy:
  - FRE-FORMAL.AFFECTED-01
  - FRE-FORMAL.TIMEOUT-01
  - FRE-FORMAL.FAILURE-01
  - FRE-FORMAL.AXIOMUSE-01
  - FRE-FORMAL.AXIOMDECL-01
  - FRE-FORMAL.AXIOMRULE-01
  trace:
  - ADR-FORMAL.LANGUAGES-02
  - ADR-CHECK.CI-02
coverage:
  satisfy:
  - FDS
---

**Decision:** the CI check ([ADR-CHECK.CI-02](CHECK.CI.md)) runs the checker of each formal model and proof that a change touches: those whose formal files the change alters, and the proofs whose code under proof it changes, which a proof names by crate and module ([FRE-FORMAL.AFFECTED-01](../FRE/FORMAL.AFFECTED.md)).

- The project file sets the command that checks each language, and a time limit. At the limit, the check stops the command and reports it as failed by time-out ([FRE-FORMAL.TIMEOUT-01](../FRE/FORMAL.TIMEOUT.md)).
- A failed check reports, from the checker's output as the language's extension reads it, the properties or theorems that failed, the artifacts they formalise, and the output itself ([FRE-FORMAL.FAILURE-01](../FRE/FORMAL.FAILURE.md)).
- For each theorem of a Lean proof, the check asks Lean, with its `#print axioms` command, for the axioms that the theorem rests on, those it reaches through the theorems it uses included, and leaves out the axioms of Lean's own logic: propext, Classical.choice and Quot.sound ([FRE-FORMAL.AXIOMUSE-01](../FRE/FORMAL.AXIOMUSE.md)).
- An artifact states an axiom by naming it with a macro of its environment, as the formal text writes it ([FRE-FORMAL.AXIOMDECL-01](../FRE/FORMAL.AXIOMDECL.md)).
- A default rule, blocking by default, fails a proof that rests on an axiom that no accepted or implemented artifact states. No artifact can state sorryAx, on which an unfinished Lean proof rests ([FRE-FORMAL.AXIOMRULE-01](../FRE/FORMAL.AXIOMRULE.md)).

**Context:** [HLR-FORMAL.CHECK-01](../HLR/FORMAL.CHECK.md) fails a change that makes a model or a proof fail its check, and [HLR-FORMAL.AXIOMS-01](../HLR/FORMAL.AXIOMS.md) reports proofs that rest on axioms that nobody accepted.

**Alternatives:**

- Every model and proof checked on every change: simpler, but model checks and proofs take long.
- Checks run by the service: no tools to install in the project's continuous integration, but the service would need every checker, and Lean's toolchain, for every project.

**Consequences:** a project's continuous integration must provide the checkers it uses: everystate or TLC, and Lean with Aeneas's library, Charon and its pinned compiler. Axioms are named in full, as Lean prints them, so that the names that artifacts state match.
