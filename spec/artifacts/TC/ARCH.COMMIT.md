---
version: 1
status: draft
title: Accepted only once stored
relationships:
  verify:
  - REQ-ARCH.COMMIT-01
coverage:
  satisfy:
  - IMP
---

**Method:** API, with faults injected into the store; on a workstation; with the bootstrap release.

**Steps:**

1. Hold the store's commit of an acceptance. Expect no answer to the request until the commit returns ([REQ-ARCH.COMMIT-01](../REQ/ARCH.COMMIT.md)).
2. Cut the power of the database's machines just after an acceptance is reported, and start them again. Expect the change set in the store ([REQ-ARCH.COMMIT-01](../REQ/ARCH.COMMIT.md)).
3. On a workstation, kill the process just after an acceptance is reported, and start it again. Expect the change set in the store ([REQ-ARCH.COMMIT-01](../REQ/ARCH.COMMIT.md)).
4. In the bootstrap release, merge a change set's commit on the local main line without pushing it. Expect it not accepted; push it, and expect it accepted ([REQ-ARCH.COMMIT-01](../REQ/ARCH.COMMIT.md)).
