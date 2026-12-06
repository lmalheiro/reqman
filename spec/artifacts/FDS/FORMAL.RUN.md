---
version: 1
status: draft
title: Running the formal checks
relationships:
  satisfy:
  - ADR-FORMAL.CHECKS-01
  trace:
  - FDS-CHECK.CICHECK-02
  - SDS-CODE.EXTENSIONS-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The CI check runs the checker of each formal model and proof that a change touches ([ADR-FORMAL.CHECKS-01](../ADR/FORMAL.CHECKS.md)).

**Steps:**

1. Select the models and proofs whose formal files the change alters, and the proofs whose front matter names a crate and a module whose files the change alters, which Cargo's metadata locates ([FRE-FORMAL.AFFECTED-01](../FRE/FORMAL.AFFECTED.md)).
2. For each, run the command that the project file sets for its language, in a process group of its own, and stop the group at the time limit, reporting the check as failed by time-out ([FRE-FORMAL.TIMEOUT-01](../FRE/FORMAL.TIMEOUT.md)).
3. Pass the checker's output to the language's extension, which returns the properties or theorems that failed; report each, with the artifacts it formalises and the output ([FRE-FORMAL.FAILURE-01](../FRE/FORMAL.FAILURE.md)).
4. For a Lean proof, run Lean on a file that imports the proof and prints the axioms of each of its theorems with `#print axioms`, and leave out propext, Classical.choice and Quot.sound ([FRE-FORMAL.AXIOMUSE-01](../FRE/FORMAL.AXIOMUSE.md)).
5. Report, as a breach of the rule on axioms, each theorem that rests on an axiom that the front matter of no accepted or implemented artifact names ([FRE-FORMAL.AXIOMRULE-01](../FRE/FORMAL.AXIOMRULE.md)). The schema of front matter refuses sorryAx.
