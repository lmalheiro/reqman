---
version: 1
status: draft
title: Deriving suspect marks
relationships:
  satisfy:
  - ADR-IMPACT.SUSPECT-02
  trace:
  - FDS-COLLAB.ACCEPT-02
  - FDS-MODEL.OPENITEMS-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman derives the suspect marks from the log and the reviews, and writes none ([ADR-IMPACT.SUSPECT-02](../ADR/IMPACT.SUSPECT.md)).

**Steps:**

1. For each accepted change set, in the order of the log, and for each artifact that it alters, removes or deprecates, take every artifact that, in the state before the change set, was the source of a relationship to it or in conflict with it. Each gets a mark: the altered artifact, its versions before and after, and the change set ([FRE-IMPACT.MARK-02](../FRE/IMPACT.MARK.md)).
2. A change set that moves a dependency to another release yields a mark for each alteration, deprecation or removal of an interface artifact between the two releases, on the project's artifacts that relate to it ([FRE-MODULE.UPSUSPECT-01](../FRE/MODULE.UPSUSPECT.md)).
3. A review names the dependent and the latest alteration that it answers, and clears that mark and every earlier mark on the dependent. A change set that names the marks it answers records a review for each when it is accepted ([FDS-COLLAB.ACCEPT-02](COLLAB.ACCEPT.md)).
4. An agent's review of an accepted or implemented dependent waits, and clears nothing until a human user's approval follows it. The waiting reviews form a queue, from which a human user approves or rejects several at a time, in one transaction ([FRE-AGENT.REVIEWBATCH-01](../FRE/AGENT.REVIEWBATCH.md)).

**Invariants:** the service keeps the open marks in an index, which it updates with each accepted change set and each review, and which equals the one that replaying the log and the reviews builds. In the bootstrap release, the log is the main line ([FDS-INTEROP.MAINLINE-02](INTEROP.MAINLINE.md)) and the reviews are files ([SDS-INTEROP.LAYOUT-02](../SDS/INTEROP.LAYOUT.md)).
