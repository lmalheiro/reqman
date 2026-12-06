---
version: 1
status: draft
title: Specification in the build
relationships:
  deriveReqt:
  - HLR-MODULE.PACKAGE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall keep a project's specification where the build system of the governed system's source project lists it among the project's packages, with a name and a version.

*Rationale:* in a Cargo workspace, for instance, the specification is then a member crate. Its name lets other packages depend on it, and its version tells which release of the specification a build uses.
