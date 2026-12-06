---
version: 1
status: draft
title: Who approves an agent's change
relationships:
  deriveReqt:
  - HLR-AGENT.APPROVAL-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall accept the approval of an agent's change set only from a human user whose role in the project allows approving change sets, the human user on whose behalf the agent acted included.

*Rationale:* the agent acts for its human user, who answers for its change. A project that wants another person to approve as well requires review ([HLR-COLLAB.REVIEW-01](../HLR/COLLAB.REVIEW.md)), which does not count the human user on whose behalf the agent acted.
