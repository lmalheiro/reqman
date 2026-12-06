---
version: 1
status: draft
title: Dismissed candidates stay so
relationships:
  deriveReqt:
  - HLR-CONFLICT.CANDIDATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a check detects a candidate conflict that a human user has dismissed, and neither of its artifacts has taken a new version since the dismissal, THEN reqman shall leave the candidate unreported.

*Rationale:* a dismissal that the next check overturned would make users dismiss the same candidate on every run. A new version changes what was weighed, and the candidate is reported again.
