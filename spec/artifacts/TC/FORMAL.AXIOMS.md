---
version: 1
status: draft
title: Axioms that proofs rest on
relationships:
  verify:
  - FRE-FORMAL.AXIOMUSE-01
  - FRE-FORMAL.AXIOMDECL-01
  - FRE-FORMAL.AXIOMRULE-01
  - FDS-FORMAL.RUN-01
coverage:
  satisfy:
  - IMP
---

**Method:** surfaces, for `reqman check`, with Lean.

**Setup:** a theorem that uses a lemma resting on a declared axiom, and that itself uses `propext`.

**Steps:**

1. Check the proof. Expect the theorem's axioms to be the declared axiom alone, reached through the lemma, without `propext`, `Classical.choice` or `Quot.sound` ([FRE-FORMAL.AXIOMUSE-01](../FRE/FORMAL.AXIOMUSE.md)).
2. Declare the axiom's name in a draft artifact. Expect the axiom stated by it, and the check failed on the blocking rule on axioms ([FRE-FORMAL.AXIOMDECL-01](../FRE/FORMAL.AXIOMDECL.md), [FRE-FORMAL.AXIOMRULE-01](../FRE/FORMAL.AXIOMRULE.md)).
3. Accept the artifact. Expect the check passed ([FRE-FORMAL.AXIOMRULE-01](../FRE/FORMAL.AXIOMRULE.md)).
4. Write `sorryAx` among an artifact's axioms. Expect the front matter refused ([FDS-FORMAL.RUN-01](../FDS/FORMAL.RUN.md)).
