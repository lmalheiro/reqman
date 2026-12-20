---
version: 1
status: draft
title: Roles checked on every request
relationships:
  satisfy:
  - FRE-TENANT.IMMEDIATE-01
  - FRE-TENANT.ROLES-01
  - FRE-TENANT.ROLEUNION-01
  - FRE-TENANT.OFFERED-01
  - FRE-TENANT.AGENTSCOPE-01
  - FRE-AGENT.APPROVER-01
  trace:
  - ADR-TENANT.AUTH-02
  - ADR-AGENT.PROTOCOL-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:**

- Each operation of the API declares the permission it needs, and a role is a set of permissions. The default roles are reader, author, reviewer and maintainer, each with the permissions of the role before it and its own ([FRE-TENANT.ROLES-01](../FRE/TENANT.ROLES.md)).
- At each request, the service reads from the store the roles that the user holds in the project, directly and through groups, and allows the request if any of them holds the permission ([FRE-TENANT.ROLEUNION-01](../FRE/TENANT.ROLEUNION.md)). No token or session keeps roles, so a change of role applies from the user's next request ([FRE-TENANT.IMMEDIATE-01](../FRE/TENANT.IMMEDIATE.md)).
- An agent's token carries the set of permissions that its user chose. An agent's request is allowed only if both its user's roles and that set allow it ([FRE-TENANT.AGENTSCOPE-01](../FRE/TENANT.AGENTSCOPE.md)).
- Approving a change set is a permission: an agent's change set takes approvals only from human users who hold it, the user on whose behalf the agent acted included ([FRE-AGENT.APPROVER-01](../FRE/AGENT.APPROVER.md)).
- A client asks the service which operations the user may perform in a project, and offers only those ([FRE-TENANT.OFFERED-01](../FRE/TENANT.OFFERED.md)).

**Context:** [HLR-TENANT.ROLE-01](../HLR/TENANT.ROLE.md), [HLR-TENANT.GROUP-01](../HLR/TENANT.GROUP.md), [HLR-TENANT.ACCESS-01](../HLR/TENANT.ACCESS.md), [HLR-TENANT.DELEGATE-01](../HLR/TENANT.DELEGATE.md) and [HLR-AGENT.APPROVAL-01](../HLR/AGENT.APPROVAL.md).

**Alternatives:**

- Roles carried in the session or the token: no read of the store per request, but a change of role would wait for the next sign-in.
- Policies in a language such as Cedar: finer rules, but a second language, where roles meet the requirements.

**Consequences:** an index by user and project keeps the read per request cheap. The OpenAPI document gives each operation's permission, so that agents learn it with the operation ([ADR-AGENT.PROTOCOL-01](AGENT.PROTOCOL.md)).
