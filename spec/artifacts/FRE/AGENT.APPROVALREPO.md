---
version: 1
status: draft
title: Approval in pull requests
relationships:
  deriveReqt:
  - HLR-AGENT.APPROVAL-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a pull request carries an agent's change that alters an artifact whose status is accepted or implemented, or that sets an artifact's status to accepted, THEN reqman shall fail the pull request's check until a human user whose role allows approving change sets approves the pull request.

*Rationale:* in the bootstrap release, the specification is held in the repository only ([HLR-SCOPE.BOOTSTRAP-01](../HLR/SCOPE.BOOTSTRAP.md)), and changes reach it through pull requests. reqman knows the agent's part in a change from its commits ([FRE-AGENT.REPOPROV-01](AGENT.REPOPROV.md)). How the approval is recorded on the pull request is for a decision: a hosting service may not let the author of a pull request approve it.
