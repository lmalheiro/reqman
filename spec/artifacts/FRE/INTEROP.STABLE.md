---
version: 1
status: draft
title: Unaltered artifacts keep lines
relationships:
  deriveReqt:
  - HLR-INTEROP.VCS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman writes a change set to the repository, reqman shall leave unchanged, in their place, the lines of each artifact and narrative section whose content the change set leaves unchanged.
