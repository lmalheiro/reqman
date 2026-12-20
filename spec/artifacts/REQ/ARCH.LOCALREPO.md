---
version: 1
status: draft
title: Work on a local clone
relationships:
  deriveReqt:
  - HLR-ARCH.DESKTOP-01
  - ADR-ARCH.STORAGE-03
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The desktop client shall let a human user perform each of its operations on a specification held in a clone of the specification's repository on the user's workstation.

*Rationale:* in the bootstrap release, the repository holds the only copy of a specification, and the service that reads it runs on the developer's workstation ([ADR-ARCH.STORAGE-03](../ADR/ARCH.STORAGE.md)). The desktop client, through which a human user performs every operation ([HLR-ARCH.DESKTOP-01](../HLR/ARCH.DESKTOP.md)), works there.
