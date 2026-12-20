---
version: 2
status: draft
title: Accounts in one shared database
relationships:
  satisfy:
  - FRE-TENANT.NEWACCOUNT-01
  - FRE-TENANT.NEWPROJECT-01
  - FRE-TENANT.NOTFOUND-01
  - FRE-TENANT.SCOPED-01
  - FRE-TENANT.UNSHARE-01
  trace:
  - ADR-ARCH.TIERS-01
coverage:
  satisfy:
  - SDS
---

**Decision:**

- All accounts share one database, and each row of an account's data carries its account. PostgreSQL's row-level security filters every query by the account that the request acts in, as a second guard behind the service's own checks.
- The operator creates an account, naming its first administrator, with the operator's commands of the reqman program ([FRE-TENANT.NEWACCOUNT-01](../FRE/TENANT.NEWACCOUNT.md)). An account's administrators create its projects ([FRE-TENANT.NEWPROJECT-01](../FRE/TENANT.NEWPROJECT.md)).
- A request for a project of an account of which the user is not a member is answered as one for a project that does not exist ([FRE-TENANT.NOTFOUND-01](../FRE/TENANT.NOTFOUND.md)). Searches, lists and reports leave out what the user may not read within the query that computes them, not after it ([FRE-TENANT.SCOPED-01](../FRE/TENANT.SCOPED.md)).
- The share of a release is a record. Withdrawing it is a further record, after which reqman refuses new dependencies on the release, while the projects that depend on it keep reading it ([FRE-TENANT.UNSHARE-01](../FRE/TENANT.UNSHARE.md)).

**Context:** [HLR-TENANT.ACCOUNT-01](../HLR/TENANT.ACCOUNT.md), [HLR-TENANT.ISOLATION-01](../HLR/TENANT.ISOLATION.md) and [HLR-TENANT.SHARE-01](../HLR/TENANT.SHARE.md).

**Alternatives:**

- A database per account: the strongest isolation, but as many databases to run, migrate and back up as there are accounts.
- A schema per account: isolation by name, but each change of schema is made once per account.

**Consequences:** one database to run and to migrate ([ADR-SCOPE.MIGRATION-01](SCOPE.MIGRATION.md)). Isolation rests on two guards, which tests exercise across accounts. A workstation holds one account, with its user and the people whom that user lets in ([HLR-TENANT.REMOTE-01](../HLR/TENANT.REMOTE.md)).
