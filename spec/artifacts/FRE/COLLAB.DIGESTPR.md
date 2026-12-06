---
version: 1
status: draft
title: Account on the pull request
relationships:
  deriveReqt:
  - HLR-COLLAB.DIGEST-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a pull request carries a change to a project's specification in its repository, reqman shall attach to the pull request the presentation, artifact by artifact, that [HLR-COLLAB.DIGEST-01](../HLR/COLLAB.DIGEST.md) gives a change set opened for review.

*Rationale:* the hosting service shows a pull request as differences of lines, which split and mix artifacts. In the bootstrap release, every change to the specification comes through a pull request ([HLR-SCOPE.BOOTSTRAP-01](../HLR/SCOPE.BOOTSTRAP.md)).
