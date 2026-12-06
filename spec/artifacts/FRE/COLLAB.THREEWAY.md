---
version: 1
status: draft
title: Reconciling from three states
relationships:
  deriveReqt:
  - HLR-COLLAB.CONCURRENT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user reconciles two change sets that alter the same artifact, reqman shall show the artifact as each change set left it and as it was before both.

*Rationale:* the earlier state shows what each change set changed, and so which of the two changes to keep where they overlap.
