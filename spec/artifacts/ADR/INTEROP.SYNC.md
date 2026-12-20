---
version: 1
status: draft
title: Service as a Git client
relationships:
  satisfy:
  - HLR-INTEROP.SYNC-01
  - FRE-INTEROP.SYNCORDER-01
  - FRE-INTEROP.SYNCCLASH-01
  - FRE-INTEROP.SYNCSTATE-01
  trace:
  - ADR-ARCH.STORAGE-03
  - ADR-MODEL.LOG-02
coverage:
  satisfy:
  - FDS
---

**Decision:** where the service holds a specification, it keeps the repository's copy in step as a Git client of the repository, through one worker per project at a time, which holds a lease in the store.

- Outwards, the worker commits each change set accepted in the service to the main line, one commit per change set, with its author and its provenance, and with the records written since, as files; then it pushes. Inwards, when the code host reports a push, or at an interval, it fetches the main line and takes each change made there as a change set ([ADR-ARCH.STORAGE-03](ARCH.STORAGE.md)).
- Changes cross in the order of their acceptance: the worker pushes only on top of the main line that it last fetched, so that a change made in the repository meanwhile is taken in first ([FRE-INTEROP.SYNCORDER-01](../FRE/INTEROP.SYNCORDER.md)).
- If a change taken in alters an artifact that a change set accepted in the service, and not yet pushed, also alters, neither crosses: reqman opens their reconciliation, as for concurrent change sets ([FRE-INTEROP.SYNCCLASH-01](../FRE/INTEROP.SYNCCLASH.md)).
- reqman shows, for each project, whether its two copies are in step, listing the change sets waiting to cross in each direction ([FRE-INTEROP.SYNCSTATE-01](../FRE/INTEROP.SYNCSTATE.md)).

**Context:** [HLR-INTEROP.SYNC-01](../HLR/INTEROP.SYNC.md) carries each change accepted in one copy to the other, from the release after the bootstrap one.

**Alternatives:**

- The repository as the only store in every release: rejected in [ADR-ARCH.STORAGE-03](ARCH.STORAGE.md).
- A pull request opened by the service for each of its change sets: the host's review would apply, but each change set would be reviewed twice, and would wait for a merge outside reqman.

**Consequences:** the main line must accept pushes from reqman's identity, an exception that branch protection allows for an application or a deploy key; what reqman pushes was reviewed in reqman ([HLR-COLLAB.REVIEW-01](../HLR/COLLAB.REVIEW.md)). [REQ-INTEROP.SYNCDELAY-01](../REQ/INTEROP.SYNCDELAY.md) bounds the time a change takes to cross. The two copies in step are among the first candidates for a TLA+ model ([the TLA+ appendix](../../sections/formal-verification-with-tla.md)).
