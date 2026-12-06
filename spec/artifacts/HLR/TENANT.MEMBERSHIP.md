---
version: 1
status: draft
title: Users in several accounts
coverage:
  refine:
  - UC-TENANT.ADMIN-01: Show an administrator adding to the account a user who already belongs to another account, with a role of this account's own.
  deriveReqt:
  - FRE-TENANT.ONESIGNIN-01: Let a user reach every account they belong to with one identity and one sign-in.
---

reqman shall let one user be a member of several accounts, with a role in each account that does not depend on the user's roles in the others.

*Rationale:* a person may work for several organisations, or on several teams that keep separate accounts, and hold a different responsibility in each.
