---
version: 1
status: draft
title: Web client operations
relationships:
  deriveReqt:
  - HLR-ARCH.WEB-01
  - ADR-ARCH.CLIENTS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The web client shall offer every operation that the desktop client offers, except the operations on a clone of a repository on the user's workstation.

*Rationale:* [HLR-ARCH.WEB-01](../HLR/ARCH.WEB.md) lets derived requirements reserve operations to the desktop client, and names the work on a local clone as the first to reserve. A browser cannot run Git on the user's files, and a service in the cloud cannot reach them ([ADR-ARCH.CLIENTS-01](../ADR/ARCH.CLIENTS.md)).
