---
version: 1
status: draft
title: Changes of role take effect
relationships:
  deriveReqt:
  - HLR-TENANT.GROUP-01
  - HLR-TENANT.ACCESS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN an administrator changes the roles that a user holds in a project, directly or by changing the user's groups, reqman shall apply the change from the user's next request.

*Rationale:* a user's roles come from those given to the user and to the user's groups ([HLR-TENANT.ROLE-01](../HLR/TENANT.ROLE.md)), so a change of either, such as removing a member from a group ([HLR-TENANT.GROUP-01](../HLR/TENANT.GROUP.md)), changes what the user may do ([HLR-TENANT.ACCESS-01](../HLR/TENANT.ACCESS.md)). Applied at once, a right withdrawn cannot still be used.
