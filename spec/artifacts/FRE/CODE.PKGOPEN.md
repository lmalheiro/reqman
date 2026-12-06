---
version: 1
status: draft
title: Packages, then their modules
relationships:
  deriveReqt:
  - HLR-CODE.PACKAGES-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user opens a package in the view of the governed system's packages and their dependencies, reqman shall display the package's modules and the dependencies between them.

*Rationale:* a source project of many packages, each of many modules, would not fit one readable graph.
