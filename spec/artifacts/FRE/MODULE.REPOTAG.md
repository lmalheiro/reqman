---
version: 1
status: draft
title: Releases marked in the repository
relationships:
  deriveReqt:
  - HLR-MODULE.RELEASE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user creates a release of a project's specification, reqman shall mark the state of the project's repository that the release labels, under a name that the project forms from the release's label.

*Rationale:* the code's releases are marked in the repository too, by tags for instance. The project forms the name so that the specification's marks do not collide with those of its code, whose version numbers differ ([HLR-MODULE.TRACK-01](../HLR/MODULE.TRACK.md)).
