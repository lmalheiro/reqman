---
version: 1
status: draft
title: Workstation and cloud deployment
coverage:
  deriveReqt:
  - REQ
  satisfy:
  - ADR
---

The reqman service shall run, from the same release, both on a single workstation and as several instances on a cloud platform.

The cloud platforms are left to a derived requirement.

*Rationale:* a developer can run reqman alone, while a team or organisation runs it as a shared, scalable service ([HLR-ARCH.SCALE-01](ARCH.SCALE.md), [HLR-ARCH.FAULT-01](ARCH.FAULT.md)).
