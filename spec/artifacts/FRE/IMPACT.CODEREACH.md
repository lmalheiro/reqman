---
version: 1
status: draft
title: Code citing reached dependents
relationships:
  deriveReqt:
  - HLR-IMPACT.SOURCE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user requests the impact of a change set, reqman shall also list the citations, in the governed system's source code, of the dependents that the change set reaches, up to the depth that the user requests.

*Rationale:* code cites mostly the artifacts at the end of a refinement chain, such as functional requirements and designs, while a change set may alter an artifact at its head.
