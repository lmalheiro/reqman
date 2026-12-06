---
version: 1
status: draft
title: Open items in the checks
relationships:
  deriveReqt:
  - HLR-CHECK.FINDINGS-01
  - HLR-IMPACT.SUSPECT-01
  - HLR-CONFLICT.CANDIDATE-01
  - HLR-CONFLICT.RECORD-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user requests the checks of a project's specification, reqman shall list the specification's open items: its suspect artifacts, its open findings, its unconfirmed candidate conflicts and its open conflicts.

*Rationale:* each parent keeps one kind of item open until a user acts on it: a suspect mark until a review ([HLR-IMPACT.SUSPECT-01](../HLR/IMPACT.SUSPECT.md)), a finding until its resolution ([HLR-CHECK.FINDINGS-01](../HLR/CHECK.FINDINGS.md)), a candidate conflict until it is confirmed or dismissed ([HLR-CONFLICT.CANDIDATE-01](../HLR/CONFLICT.CANDIDATE.md)), and a conflict until its resolution ([HLR-CONFLICT.RECORD-01](../HLR/CONFLICT.RECORD.md)). Listed with the checks, all four show in one place what is left to do.
