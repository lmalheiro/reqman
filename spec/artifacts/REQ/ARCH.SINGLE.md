---
version: 1
status: draft
title: One process on a workstation
relationships:
  deriveReqt:
  - HLR-ARCH.DEPLOY-01
  - ADR-ARCH.TIERS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The reqman service shall run on a single workstation as one process, which holds its store in the workstation's file system and needs no other service.

*Rationale:* the workstation of [HLR-ARCH.DEPLOY-01](../HLR/ARCH.DEPLOY.md), on which a developer runs reqman alone, as with the bootstrap release. [ADR-ARCH.TIERS-01](../ADR/ARCH.TIERS.md) gives that process an embedded SQLite database, or, in the bootstrap release, the clone of the repository.
