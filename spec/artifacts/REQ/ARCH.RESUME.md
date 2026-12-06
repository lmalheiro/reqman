---
version: 1
status: draft
title: Clients reconnect by themselves
relationships:
  deriveReqt:
  - HLR-ARCH.FAULT-01
  - ADR-ARCH.TIERS-01
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

IF a client's connection to an instance of the reqman service ends, THEN the client shall connect to the service again and receive the events that it missed, without any action of its user.

*Rationale:* the event channel ties a client to one instance ([ADR-ARCH.TIERS-01](../ADR/ARCH.TIERS.md)). When that instance fails, [HLR-ARCH.FAULT-01](../HLR/ARCH.FAULT.md) asks that the others serve the client.
