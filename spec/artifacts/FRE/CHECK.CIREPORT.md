---
version: 1
status: draft
title: Report of a CI check
relationships:
  deriveReqt:
  - HLR-CHECK.CI-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman checks a change in continuous integration, reqman shall report every breach that the change brings in, blocking or not, with the artifact, or the location in the source code, where each breach lies.
