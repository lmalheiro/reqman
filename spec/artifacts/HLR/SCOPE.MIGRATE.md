---
version: 1
status: draft
title: Specifications carried forward
coverage:
  refine:
  - UC-SCOPE.MIGRATE-01: "Show a project's maintainer moving the project to a later reqman release: what they check before and after the move, and what they do when it fails."
  deriveReqt:
  - FRE-SCOPE.CARRY-01: "List what a move carries over: every version of every artifact, every earlier state of every narrative section, the change sets with their authors, provenance and times, the releases, and what is not text of the specification, such as suspect marks, conflicts, findings, reviews and threads."
  - FRE-SCOPE.ROLLBACK-01: "Settle what a move does when it cannot carry an element over: the project stays in the earlier release, unchanged, and the user learns which element failed."
---

WHEN a user moves a project to a later reqman release, reqman shall carry the project's specification, with its history, into that release without loss.

*Rationale:* without it, no release could hold the specification of the next ([HLR-SCOPE.SELFHOST-01](SCOPE.SELFHOST.md)), and no project could take up a new release of reqman without rewriting its specification. Every release after the bootstrap release meets it.
