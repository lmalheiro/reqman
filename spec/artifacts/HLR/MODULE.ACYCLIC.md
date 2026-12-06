---
version: 1
status: draft
title: No cyclic dependencies
coverage:
  deriveReqt:
  - FRE-MODULE.CYCLE-01: "Settle that a dependency on any release of the project's own specification closes a cycle, and specify what the rejection shows: the chain of specifications and releases that closes it."
---

IF a declared dependency would make a project's specification depend on itself through other specifications, THEN reqman shall reject the dependency.
