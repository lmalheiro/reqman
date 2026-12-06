---
version: 1
status: draft
title: Requirements the code lacks
relationships:
  deriveReqt:
  - HLR-MODULE.TRACK-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user selects a release of the governed system's source project, reqman shall list the artifacts that the releases of the specification later than the one it tracks add, alter, deprecate or remove.

*Rationale:* several releases of the specification may come before the next release of the code. The list is what the code has yet to catch up with.
