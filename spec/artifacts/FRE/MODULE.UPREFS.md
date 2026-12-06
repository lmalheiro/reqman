---
version: 1
status: draft
title: References follow the upgrade
relationships:
  deriveReqt:
  - HLR-MODULE.UPGRADE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall update, in the change set that moves a project's dependency to another release, each reference to an interface artifact that the later release gives a new version.
