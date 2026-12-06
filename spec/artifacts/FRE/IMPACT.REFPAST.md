---
version: 1
status: draft
title: History keeps its references
relationships:
  deriveReqt:
  - HLR-IMPACT.REFERENCES-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman updates the references to an artifact that takes a new version, reqman shall leave unchanged the references that earlier versions of artifacts, earlier states of narrative sections, and releases hold.

*Rationale:* the history records what each artifact stated when it was accepted ([HLR-MODEL.HISTORY-01](../HLR/MODEL.HISTORY.md)), and a release records what the specifications that depend on it rely on ([HLR-MODULE.RELEASE-01](../HLR/MODULE.RELEASE.md)).
