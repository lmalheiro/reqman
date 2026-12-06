---
version: 1
status: draft
title: Authorising a request
relationships:
  satisfy:
  - ADR-TENANT.ACCESS-01
  trace:
  - SDS-TENANT.SCHEMA-02
  - SDS-ARCH.API-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Each request is authorised from the store, at the time it is made ([ADR-TENANT.ACCESS-01](../ADR/TENANT.ACCESS.md)).

**Steps:**

1. Take the operation's permission from the table of operations from which the OpenAPI document is generated.
2. Take the account and the project from the request's path. If the user is not a member of the account, answer as for a project that does not exist ([FRE-TENANT.NOTFOUND-01](../FRE/TENANT.NOTFOUND.md)).
3. Open the request's transaction with its account and its user set for the row-level policies ([SDS-TENANT.SCHEMA-02](../SDS/TENANT.SCHEMA.md)).
4. Read the user's roles in the project, directly and through groups, and allow the request if one of them holds the permission ([FRE-TENANT.ROLEUNION-01](../FRE/TENANT.ROLEUNION.md)). For an agent, also require the permission among those of its token ([FRE-TENANT.AGENTSCOPE-01](../FRE/TENANT.AGENTSCOPE.md)).
5. For an approval of an agent's change set, also require that the user be human ([FRE-AGENT.APPROVER-01](../FRE/AGENT.APPROVER.md)).
6. Refuse otherwise, with a problem detail that names the permission and the roles that hold it.

**Invariants:** queries that list, search or report join the user's grants, so that the query itself leaves out what the user may not read ([FRE-TENANT.SCOPED-01](../FRE/TENANT.SCOPED.md)). The operation that answers which operations the user may perform in a project takes the same steps for each operation ([FRE-TENANT.OFFERED-01](../FRE/TENANT.OFFERED.md)). Since nothing keeps roles between requests, a change of role applies from the next request ([FRE-TENANT.IMMEDIATE-01](../FRE/TENANT.IMMEDIATE.md)).
