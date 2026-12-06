---
version: 1
status: draft
title: Relationships to dependencies
relationships:
  deriveReqt:
  - HLR-MODULE.DEPEND-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall let a user add a relationship of any kind from an artifact of a project to an interface artifact of a release on which the project depends.

*Rationale:* a requirement of one specification may derive from another specification's, and a design may satisfy it; the kinds that cross are those used within one specification.
