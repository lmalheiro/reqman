---
version: 2
status: draft
title: Accounts, grants and tokens
relationships:
  satisfy:
  - ADR-TENANT.ACCOUNTS-02
  - ADR-TENANT.AUTH-02
  - ADR-TENANT.ACCESS-01
  trace:
  - SDS-MODEL.STORE-03
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The tables of accounts and access lie in the store, beside those of the specifications ([ADR-TENANT.ACCOUNTS-02](../ADR/TENANT.ACCOUNTS.md)).

**Elements:**

- `accounts`; `users`, each with the user name that mentions use; `identities`, each an issuer and a subject of an identity provider, which belongs to one user ([FRE-TENANT.ONESIGNIN-01](../FRE/TENANT.ONESIGNIN.md)); and `memberships` of users in accounts, which mark the account's administrators.
- `projects`, each in its account; `groups` and their members; `roles`, each a set of permissions, with the four default roles of [FRE-TENANT.ROLES-01](../FRE/TENANT.ROLES.md); and `grants`, each of which gives a user or a group a role in a project.
- `sessions` and `agent_tokens`, each kept by a SHA-256 digest of its secret, never by the secret itself. A session holds its user and the time of its last request. A token holds its user, its agent's name, the permissions that the user chose, and the time of its revocation, if any ([ADR-TENANT.AUTH-02](../ADR/TENANT.AUTH.md)).
- An index of grants by user and project, which gives a user's roles in a project, directly and through groups, in one query ([ADR-TENANT.ACCESS-01](../ADR/TENANT.ACCESS.md)).

**Invariants:** each table of an account's data carries the account, and a row-level security policy of PostgreSQL limits every query to the rows of the account in which the request acts. The service reaches the database with a role that owns no table, so that the policies bind it. SQLite, which serves the one account of a workstation ([SDS-ARCH.WORKSTATION-03](ARCH.WORKSTATION.md)), needs no such policy.
