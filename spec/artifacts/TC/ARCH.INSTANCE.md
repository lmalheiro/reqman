---
version: 1
status: draft
title: No state kept in an instance
relationships:
  verify:
  - REQ-ARCH.STATELESS-01
  - SDS-ARCH.INSTANCE-01
coverage:
  satisfy:
  - IMP
---

**Method:** API, with three instances; inspection of the store.

**Steps:**

1. Carry out a session's requests, from sign-in through a draft and its edits to submission, approval, acceptance and a job, each sent to the next instance in turn. Expect each served ([REQ-ARCH.STATELESS-01](../REQ/ARCH.STATELESS.md)).
2. Repeat, restarting every instance halfway. Expect the session to go on where it was ([REQ-ARCH.STATELESS-01](../REQ/ARCH.STATELESS.md)).
3. Expect sessions, tokens, roles, drafts, jobs, leases and events among the store's rows ([SDS-ARCH.INSTANCE-01](../SDS/ARCH.INSTANCE.md)).
4. Read a project while a change set of it is being accepted. Expect the read served from the state before the acceptance, without waiting ([SDS-ARCH.INSTANCE-01](../SDS/ARCH.INSTANCE.md)).
5. Fill an instance's caches beyond their size. Expect the least recently used entries dropped, and memory within the bound ([SDS-ARCH.INSTANCE-01](../SDS/ARCH.INSTANCE.md)).
