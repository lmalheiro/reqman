---
version: 1
status: draft
title: Releases without blocking breaches
relationships:
  deriveReqt:
  - HLR-MODULE.RELEASE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a project's specification breaches a rule that the project marks as blocking, THEN reqman shall refuse to create a release of the specification, naming the breaches.

*Rationale:* a release is what other specifications and the code rely on, and no later change can remove a breach from it.
