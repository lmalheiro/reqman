---
version: 1
status: draft
title: Release labels unique
relationships:
  deriveReqt:
  - HLR-MODULE.RELEASE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a user creates a release of a project's specification with a label that another release of the project bears, THEN reqman shall refuse the release.
