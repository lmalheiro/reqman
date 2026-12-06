---
version: 1
status: draft
title: Everything carried forward
relationships:
  deriveReqt:
  - HLR-SCOPE.MIGRATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user moves a project to a later reqman release, reqman shall carry into that release every version of every artifact of the project, every earlier state of its narrative sections, its change sets with their authors, provenance and times, its releases, and its suspect marks, reviews, conflicts, findings and threads.

*Rationale:* this lists what *without loss* covers in [HLR-SCOPE.MIGRATE-01](../HLR/SCOPE.MIGRATE.md): the text of the specification, and also its history and the records that are not text.
