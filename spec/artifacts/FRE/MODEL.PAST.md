---
version: 1
status: draft
title: Earlier versions readable
relationships:
  deriveReqt:
  - HLR-MODEL.HISTORY-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user requests an earlier version of an artifact, or an earlier state of a narrative section, reqman shall return it with the change set that produced it, that change set's author, and the time it was accepted.
