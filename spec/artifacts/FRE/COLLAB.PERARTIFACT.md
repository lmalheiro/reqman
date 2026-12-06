---
version: 1
status: draft
title: Concurrency by artifact
relationships:
  deriveReqt:
  - HLR-COLLAB.CONCURRENT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall require the reconciliation of two change sets only for the artifacts and narrative sections that both alter.

*Rationale:* many authors and agents work on one specification at once; changes to different artifacts do not conflict, even when they are close in the text.
