---
version: 1
status: draft
title: Work in an account's project
relationships:
  refine:
  - HLR-TENANT.ISOLATION-01
  - HLR-TENANT.ACCESS-01
  - HLR-TENANT.DELEGATE-01
coverage:
  verify:
  - TC
---

A user works, directly and through an agent, in the projects of the accounts they belong to, within their roles.

**Actors:** a human user who belongs to two accounts; an agent that acts for them.

**Main flow:**

1. The user signs in once, and sees the projects of both accounts, each with its account.
2. In a project where the user is an author, they write a change set. The client offers no approval of change sets, which the author's role does not allow.
3. The user searches for a term. The results hold artifacts only of the projects the user may read.
4. The user lets an agent act for them, restricted to reading the specification, and the agent reads the artifacts it needs.
5. The agent submits a change set. reqman refuses it, since the user restricted the agent to reading, and says so.
6. The user revokes the agent, and reqman refuses its next request.

**Alternative flows:**

- The user requests a project of a third account, to which they do not belong. reqman answers as for a project that does not exist.
- The agent requests an operation that the user's own roles do not allow. reqman refuses it.

**Outcome:** each user and agent works within its roles, and the accounts stay apart.
