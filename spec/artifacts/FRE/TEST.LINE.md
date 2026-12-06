---
version: 1
status: draft
title: Results of the main line
relationships:
  deriveReqt:
  - HLR-TEST.STATUS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall take as the latest run the latest on the branch that the project designates as its main line, or on another branch that a user chooses.

*Rationale:* a run on a branch under review tests a change not yet accepted. Its failures should not mark the specification as failing, but the change's reviewers may want to see them.
