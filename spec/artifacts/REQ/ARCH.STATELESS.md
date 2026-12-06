---
version: 1
status: draft
title: No state kept in an instance
relationships:
  deriveReqt:
  - HLR-ARCH.SCALE-01
  - HLR-ARCH.GROW-01
  - HLR-ARCH.FAULT-01
  - ADR-ARCH.TIERS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

Each instance of the reqman service shall keep, from one request to the next, no state that another instance would need to serve a later request.

A cache that an instance can rebuild from the store is not such state.

*Rationale:* each high-level requirement it derives from needs it. An added instance serves at once, so the request rate rises with the instances ([HLR-ARCH.SCALE-01](../HLR/ARCH.SCALE.md)), and connected clients see no interruption ([HLR-ARCH.GROW-01](../HLR/ARCH.GROW.md)). A failed instance takes nothing with it that the others need ([HLR-ARCH.FAULT-01](../HLR/ARCH.FAULT.md)). [ADR-ARCH.TIERS-01](../ADR/ARCH.TIERS.md) keeps all such state in the store.
