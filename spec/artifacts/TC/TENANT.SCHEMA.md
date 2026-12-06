---
version: 1
status: draft
title: Accounts, grants and tokens
relationships:
  verify:
  - SDS-TENANT.SCHEMA-02
coverage:
  satisfy:
  - IMP
---

**Method:** API, with PostgreSQL; inspection of the schema.

**Steps:**

1. Compare the store's tables with the design. Expect each table it lists, with the account on each table of an account's data ([SDS-TENANT.SCHEMA-02](../SDS/TENANT.SCHEMA.md)).
2. Search the database for the secrets of a session and of a token. Expect neither found, only their digests ([SDS-TENANT.SCHEMA-02](../SDS/TENANT.SCHEMA.md)).
3. With the service's role, acting in one account, query each table without a condition. Expect no row of another account, and no table owned by the role ([SDS-TENANT.SCHEMA-02](../SDS/TENANT.SCHEMA.md)).
4. Ask for a user's roles in a project, held directly and through two groups. Expect them from one query of the index ([SDS-TENANT.SCHEMA-02](../SDS/TENANT.SCHEMA.md)).
