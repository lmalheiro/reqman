---
version: 1
status: draft
title: Administer an account
relationships:
  refine:
  - HLR-TENANT.ACCOUNT-01
  - HLR-TENANT.MEMBERSHIP-01
  - HLR-TENANT.GROUP-01
  - HLR-TENANT.ROLE-01
coverage:
  verify:
  - TC
---

An account's administrator sets up the account for a team.

**Actors:** the operator; an administrator of the account.

**Main flow:**

1. The operator creates the account and names its first administrator.
2. The administrator creates two projects in the account.
3. The administrator adds members. One of them already belongs to another account, and keeps their roles there; in this account, they receive a role of its own.
4. The administrator creates two groups, Authors and Reviewers, and places members in them, one member in both.
5. The administrator gives each group a role in each project, and one member a role directly.
6. Later, the administrator removes a member from Reviewers. The member loses that group's role from their next request.

**Outcome:** the account holds its projects, members and groups, each with the roles that the team needs.
