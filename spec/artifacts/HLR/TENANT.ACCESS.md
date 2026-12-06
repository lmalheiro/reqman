---
version: 1
status: draft
title: Access by project role
coverage:
  refine:
  - UC-TENANT.ACCESS-01: Show a member working within the role they hold in a project, and refused an operation that the role does not allow.
  deriveReqt:
  - FRE-TENANT.OFFERED-01: Offer a human user, in a client, only the operations their roles allow.
  - FRE-TENANT.IMMEDIATE-01: "Settle when a change of role takes effect: from the user's next request."
---

IF a user requests an operation on a project that no role the user holds in the project allows, THEN reqman shall refuse the operation.

A user holds a role in a project directly, or through a group the user belongs to ([HLR-TENANT.ROLE-01](TENANT.ROLE.md)).
