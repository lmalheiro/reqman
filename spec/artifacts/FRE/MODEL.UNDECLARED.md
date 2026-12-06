---
version: 1
status: draft
title: Undeclared prefixes reported
relationships:
  deriveReqt:
  - HLR-MODEL.TYPES-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user requests the checks of a project's specification, reqman shall report every artifact whose identifier's prefix names no type that the project declares.

*Rationale:* a change made in the repository, outside reqman ([HLR-INTEROP.EXTERNAL-01](../HLR/INTEROP.EXTERNAL.md)), can bring in such an artifact. The predecessor's tracing report flags them too.
