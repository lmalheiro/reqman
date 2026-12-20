---
version: 1
status: draft
title: Accepted only once stored
relationships:
  deriveReqt:
  - HLR-ARCH.DURABLE-01
  - ADR-ARCH.STORAGE-03
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

The reqman service shall report a change set as accepted only after its store has written the change set to non-volatile storage.

In the bootstrap release, the store is the repository: a change set is accepted when the main line that holds it reaches the repository's origin ([ADR-ARCH.STORAGE-03](../ADR/ARCH.STORAGE.md)).

*Rationale:* [HLR-ARCH.DURABLE-01](../HLR/ARCH.DURABLE.md) keeps every accepted change set through the failure of an instance, and what an instance holds only in its memory dies with it.
