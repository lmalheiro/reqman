---
version: 1
status: draft
title: Findings on earlier versions
relationships:
  deriveReqt:
  - HLR-CHECK.FINDINGS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN an artifact that has an open finding takes a new version, reqman shall keep the finding open, shown as made on the earlier version.

*Rationale:* the new version may or may not remove the breach. A user who reads it decides, and resolves the finding with the change set that removed the breach.
