---
version: 1
status: draft
title: Default roles
relationships:
  deriveReqt:
  - HLR-TENANT.ROLE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall provide the following roles, each of which allows the operations of the roles listed before it and the operations listed for it:

- **reader:** read the specification, its history, views and reports; request its checks and the impact of a change set; post in threads;
- **author:** write and submit change sets; review suspect artifacts; record findings; report candidate conflicts;
- **reviewer:** approve or reject change sets, the change sets of agents and the reviews of agents; confirm or dismiss candidate conflicts; resolve conflicts and findings;
- **maintainer:** adopt rules; declare artifact types and dependencies; mark the public interface; create releases; move the project to a later release of reqman.

*Rationale:* the holders of the reviewer and maintainer roles approve change sets ([HLR-COLLAB.REVIEW-01](../HLR/COLLAB.REVIEW.md), [HLR-AGENT.APPROVAL-01](../HLR/AGENT.APPROVAL.md)). Cumulative roles let a member hold one role per project in the simple case.
