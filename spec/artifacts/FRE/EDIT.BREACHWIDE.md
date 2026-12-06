---
version: 1
status: draft
title: Breaches through other artifacts
relationships:
  deriveReqt:
  - HLR-EDIT.VALIDATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHILE a human user edits an artifact, reqman shall display each breach of a model rule that the edit brings in through other artifacts, naming those artifacts.

Such breaches include a cycle of deriveReqt and refine relationships that the edit closes, and a reference to an artifact that a change set accepted meanwhile removed.
