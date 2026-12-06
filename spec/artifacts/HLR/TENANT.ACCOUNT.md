---
version: 1
status: draft
title: Independent accounts
coverage:
  refine:
  - UC-TENANT.ADMIN-01: "Show an account's administrator setting up the account: its projects, members and groups, and their roles."
  deriveReqt:
  - FRE-TENANT.NEWACCOUNT-01: "Settle who creates an account: the operator, who names its first administrator."
  - FRE-TENANT.NEWPROJECT-01: Let an account's administrators create the account's projects.
---

The reqman service shall host several accounts, each with its own projects, members, groups and roles.
