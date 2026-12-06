---
version: 1
status: draft
title: Both copies changed at once
relationships:
  deriveReqt:
  - HLR-INTEROP.SYNC-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF both copies of a specification alter the same artifact before either change has crossed to the other copy, THEN reqman shall carry neither change until a user reconciles the two, as for concurrent change sets ([HLR-COLLAB.CONCURRENT-01](../HLR/COLLAB.CONCURRENT.md)).
