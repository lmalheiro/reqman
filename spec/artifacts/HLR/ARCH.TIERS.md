---
version: 1
status: draft
stereotype: designConstraint
title: Client and service tiers
coverage:
  deriveReqt:
  - REQ
  satisfy:
  - ADR-ARCH.TIERS-01: Decide the tiers of the service beyond the split between clients and service (a database tier, for instance) and the interfaces between them.
  - ADR-ARCH.STORAGE-02: "Decide where the service finds the specifications: in the bootstrap release, in their repositories (HLR-INTEROP.VCS-01); from a later release, in a copy of its own, kept in step with the repository (HLR-INTEROP.SYNC-01)."
---

reqman shall separate its clients from a service that serves the specifications to them, the two communicating only through a network interface.

*Rationale:* a constraint the stakeholder sets. One service lets several clients, agents and users share each specification, and can grow by instances ([HLR-ARCH.SCALE-01](ARCH.SCALE.md)). Further tiers within the service, such as a database tier, are a design decision.
