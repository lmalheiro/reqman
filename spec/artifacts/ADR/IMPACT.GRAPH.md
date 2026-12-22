---
version: 1
status: draft
title: Impact by reverse traversal
relationships:
  satisfy:
  - FRE-IMPACT.PENDING-01
  - FRE-IMPACT.REMOVAL-02
  - FRE-IMPACT.CODEREACH-01
  trace:
  - ADR-MODEL.CORE-02
coverage:
  satisfy:
  - FDS
---

**Decision:** the core library keeps, for each state of a specification, an index of its relationships in both directions. The impact of a change set is a breadth-first traversal from the artifacts that it alters, along relationships towards their sources, the dependents, up to the requested depth. For each artifact reached, the traversal keeps the relationship that first reached it, from which a shortest chain follows. A conflict counts as a dependency in both directions ([FRE-MODEL.MUTUAL-01](../FRE/MODEL.MUTUAL.md)).

- The removal or the deprecation of an artifact counts as an alteration of it ([FRE-IMPACT.REMOVAL-02](../FRE/IMPACT.REMOVAL.md)).
- The impact of a change set that is still being written or reviewed is found by applying its edits to a copy of the state it starts from ([FRE-IMPACT.PENDING-01](../FRE/IMPACT.PENDING.md)).
- The impact also lists the citations of the dependents reached, up to the requested depth, from the citation index ([ADR-CODE.CITATIONS-03](CODE.CITATIONS.md), [FRE-IMPACT.CODEREACH-01](../FRE/IMPACT.CODEREACH.md)).

**Context:** [HLR-IMPACT.ANALYSIS-01](../HLR/IMPACT.ANALYSIS.md) lists the dependents of an altered artifact, with a shortest chain to each, and [HLR-IMPACT.SOURCE-01](../HLR/IMPACT.SOURCE.md) the citations in source code.

**Alternatives:**

- A transitive closure computed in advance: instant answers, but its size grows with the square of the artifacts, and every change set computes it again.
- Recursive queries in the store's database: no index in memory, but the clients and the command-line program, which have no database, would compute impact differently, which [ADR-MODEL.CORE-02](MODEL.CORE.md) rules out.

**Consequences:** the traversal takes time in proportion to the artifacts and relationships that it reaches, not to the specification. Being a pure function, it is among the first candidates for proofs ([the Charon and Aeneas appendix](../../sections/rust-verification-with-charon-and-aeneas.md)).
