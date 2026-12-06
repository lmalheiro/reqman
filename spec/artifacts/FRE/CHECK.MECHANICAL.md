---
version: 1
status: draft
title: Mechanical writing rules
relationships:
  deriveReqt:
  - HLR-CHECK.QUALITY-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall check, among its default writing rules, that the statement of each artifact whose type has the requirement role holds the binding word exactly once, holds no term of the project's list of vague terms and no clause of its list of escape clauses, and follows one of the EARS patterns that the [Conventions](../../sections/introduction.conventions.md) list, and that the title of each artifact is no longer than the project's limit.

*Rationale:* these are rules L1, L4, L6 and E1 of the `req-checking` skill, and the limit that diagrams put on titles, which they draw on one line. The skill's other rules need judgement: a user records their breaches as findings ([HLR-CHECK.FINDINGS-01](../HLR/CHECK.FINDINGS.md)).
