---
version: 1
status: draft
title: Roles and their operations
relationships:
  verify:
  - FRE-TENANT.ROLES-01
  - FRE-TENANT.ROLEUNION-01
  - FRE-TENANT.IMMEDIATE-01
  - FRE-TENANT.OFFERED-01
  - FDS-TENANT.AUTHORISE-01
coverage:
  satisfy:
  - IMP
---

**Method:** API; client, with the desktop and the web client.

**Setup:** a table, kept with the tests, of the operations that each default role allows, as [FRE-TENANT.ROLES-01](../FRE/TENANT.ROLES.md) lists them.

**Steps:**

1. Call each operation of the API as a user who holds one default role alone, for each role. Expect it allowed if and only if the table allows it, and each refusal to name the permission and the roles that hold it ([FRE-TENANT.ROLES-01](../FRE/TENANT.ROLES.md), [FDS-TENANT.AUTHORISE-01](../FDS/TENANT.AUTHORISE.md)).
2. Give a user the reader role directly and the reviewer role through a group. Expect the reviewer's operations allowed ([FRE-TENANT.ROLEUNION-01](../FRE/TENANT.ROLEUNION.md)).
3. Remove the user from the group between two requests. Expect the second request refused ([FRE-TENANT.IMMEDIATE-01](../FRE/TENANT.IMMEDIATE.md)).
4. Open a project in a client as a user of each role. Expect the operations offered to be those that the role allows ([FRE-TENANT.OFFERED-01](../FRE/TENANT.OFFERED.md)).
