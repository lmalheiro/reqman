---
version: 1
status: draft
title: Citations of deprecated artifacts
relationships:
  deriveReqt:
  - HLR-CODE.CITATIONS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a citation in the governed system's source code names a deprecated artifact, THEN reqman shall report the citation with its location.

*Rationale:* the code that cites it implements or verifies what the specification no longer asks for.
