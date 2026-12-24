---
version: 1
status: draft
title: Offer of a new specification
relationships:
  deriveReqt:
  - HLR-EDIT.NEWSPEC-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user opens a directory that holds no specification, reqman shall offer to start a specification in that directory.

A directory holds no specification where neither it nor the Git repository around it holds a main file that declares types of artifact.

*Rationale:* a user who has no specification yet learns how to start one at the moment they look for one.
