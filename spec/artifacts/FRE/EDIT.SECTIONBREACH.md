---
version: 1
status: draft
title: Breaches of a section edit
relationships:
  deriveReqt:
  - HLR-EDIT.NARRATIVE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHILE a human user edits a passage of a section, reqman shall display each breach of a model rule that the edit brings in, at the line that holds it, naming the rule.

A reference to an artifact that the specification does not hold is one, and a reference to an earlier version of one is another.

*Rationale:* a section's text refers to artifacts as their bodies do, and the author mends a reference best while they write it.
