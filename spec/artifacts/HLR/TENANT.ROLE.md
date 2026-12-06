---
version: 1
status: draft
title: Roles in projects
coverage:
  refine:
  - UC-TENANT.ADMIN-01: Show the administrator giving members and groups their roles in each project.
  deriveReqt:
  - FRE-TENANT.ROLES-01: Settle the roles and the operations each allows, among them the roles whose holders approve change sets (HLR-COLLAB.REVIEW-01, HLR-AGENT.APPROVAL-01).
  - FRE-TENANT.ROLEUNION-01: "Settle how roles combine when a user holds several in a project, directly and through groups: the operations of any of them are allowed."
---

reqman shall let an account's administrators give each member and each group of the account a role in each project of the account.

*Rationale:* one user may write the specification of one project and only read another's. The roles, and the operations each allows, are left to derived requirements; among them are the roles of the human users who approve change sets ([HLR-COLLAB.REVIEW-01](COLLAB.REVIEW.md), [HLR-AGENT.APPROVAL-01](AGENT.APPROVAL.md)).
