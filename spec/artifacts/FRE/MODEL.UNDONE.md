---
version: 2
status: draft
title: Undone alterations keep the version
relationships:
  deriveReqt:
  - HLR-MODEL.VERSION-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman accepts a change set whose edits leave an artifact's title and body as they were before the change set, reqman shall keep the artifact's earlier version.

*Rationale:* a new version tells every reader that what they rely on has changed; an alteration made and then undone changes nothing.
