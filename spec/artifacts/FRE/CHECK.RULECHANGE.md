---
version: 1
status: draft
title: Rules changed by change sets
relationships:
  deriveReqt:
  - HLR-CHECK.RULES-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall apply a change to the rules that a project adopts, or to their settings, only through an accepted change set.

*Rationale:* a change set is reviewed and kept in the history ([HLR-COLLAB.CHANGESET-01](../HLR/COLLAB.CHANGESET.md)). An agent that weakened a rule so that its own change passed would do so before a reviewer.
