---
version: 2
status: draft
title: What a suspect mark records
relationships:
  deriveReqt:
  - HLR-IMPACT.SUSPECT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall record a suspect mark on a dependent for each alteration that makes it suspect, with the altered artifact, its versions before and after the alteration, and the change set that altered it.

A review answers one alteration, and clears the mark of that alteration and every earlier mark on the dependent, so the reviewer weighs every alteration not yet reviewed. A dependent is suspect while it holds a mark that no review has cleared.
