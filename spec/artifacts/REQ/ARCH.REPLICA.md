---
version: 1
status: draft
title: Store survives one machine
relationships:
  deriveReqt:
  - HLR-ARCH.DURABLE-01
  - HLR-ARCH.FAULT-01
  - ADR-ARCH.TIERS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

WHILE the reqman service runs as several instances, the service shall hold each committed transaction of its store on at least two machines, none of which runs an instance of the service.

*Rationale:* with [REQ-ARCH.COMMIT-01](ARCH.COMMIT.md), the failure of an instance, or of one machine of the store, loses no accepted change set ([HLR-ARCH.DURABLE-01](../HLR/ARCH.DURABLE.md)), and leaves a store from which the remaining instances serve ([HLR-ARCH.FAULT-01](../HLR/ARCH.FAULT.md)). [ADR-ARCH.TIERS-01](../ADR/ARCH.TIERS.md) uses a replicated PostgreSQL for this.
