---
version: 1
status: draft
title: Report of a failed check
relationships:
  deriveReqt:
  - HLR-FORMAL.CHECK-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN the check of a formal model or a proof fails, reqman shall report the properties or the theorems that failed, the artifacts that they formalise, and the output of the checking tool.
