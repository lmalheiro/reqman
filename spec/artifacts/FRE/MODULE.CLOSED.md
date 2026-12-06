---
version: 1
status: draft
title: Interfaces closed under reference
relationships:
  deriveReqt:
  - HLR-MODULE.INTERFACE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user requests the checks of a project's specification, reqman shall report each reference from an interface artifact to an artifact outside the interface.

*Rationale:* a depending project could not follow such a reference ([HLR-MODULE.ENCAPSULATE-01](../HLR/MODULE.ENCAPSULATE.md)).
