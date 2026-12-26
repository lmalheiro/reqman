---
version: 2
status: draft
title: Traversing to the dependents
relationships:
  satisfy:
  - ADR-IMPACT.GRAPH-01
  trace:
  - SDS-MODEL.CORE-02
  - FDS-CODE.SCAN-04
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The impact of a change set is a breadth-first traversal, in the core library, from the artifacts that it alters to their dependents ([ADR-IMPACT.GRAPH-01](../ADR/IMPACT.GRAPH.md)).

**Steps:**

1. Take the state: the current one for an accepted change set, or, for one still being written or reviewed, a copy of its start state with its edits applied ([FRE-IMPACT.PENDING-01](../FRE/IMPACT.PENDING.md)).
2. Start, at depth 0, from each artifact that the change set alters, removes or deprecates ([FRE-IMPACT.REMOVAL-02](../FRE/IMPACT.REMOVAL.md)).
3. From each artifact reached, follow the index of relationships in reverse, from target to source, and each conflict in both directions, to each artifact not yet reached, at the next depth, up to the requested depth. Keep for each artifact the relationship by which it was first reached.
4. Give each artifact reached its depth, and the chain back to an altered artifact through the kept relationships: a shortest chain.
5. From the citation index, list the citations of each altered artifact, at any of its versions and by any key that it had before a rename ([HLR-IMPACT.SOURCE-01](../HLR/IMPACT.SOURCE.md)), and those of each artifact reached ([FRE-IMPACT.CODEREACH-01](../FRE/IMPACT.CODEREACH.md)).

**Invariants:** artifacts are visited in order of depth and then of identifier, so a change set always yields the same chains. The traversal reads only the artifacts and relationships that it reaches.
