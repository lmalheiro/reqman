---
version: 1
status: draft
title: Accepting a change set
relationships:
  verify:
  - FRE-COLLAB.ATOMIC-01
  - FRE-COLLAB.RECORD-01
  - FRE-COLLAB.STALEGONE-01
  - FDS-COLLAB.ACCEPT-01
coverage:
  satisfy:
  - IMP
---

**Method:** API, with PostgreSQL and with SQLite.

**Steps:**

1. Accept, in a build for tests, a change set whose third edit fails to apply. Expect no edit applied, the log unchanged, the change set unaccepted, and the edit named ([FRE-COLLAB.ATOMIC-01](../FRE/COLLAB.ATOMIC.md), [FDS-COLLAB.ACCEPT-01](../FDS/COLLAB.ACCEPT.md)).
2. Accept one change set and reject another. Expect each recorded with its author, description and time of submission, and the time of its acceptance or rejection ([FRE-COLLAB.RECORD-01](../FRE/COLLAB.RECORD.md)).
3. Accept a change set that removes an artifact, while another change set references that artifact. Expect the second kept unaccepted until the reference is removed ([FRE-COLLAB.STALEGONE-01](../FRE/COLLAB.STALEGONE.md)).
4. Accept twenty change sets of one project, and twenty of another, at once. Expect those of each project accepted one after another, with no gap in its log, and those of the two projects at the same time ([FDS-COLLAB.ACCEPT-01](../FDS/COLLAB.ACCEPT.md)).
5. Accept a change set that lacks an approval it needs, and one whose approval names an earlier revision. Expect each refused ([FDS-COLLAB.ACCEPT-01](../FDS/COLLAB.ACCEPT.md)).
6. Stop the instance after the commit of an acceptance and before its answer, then send the request again with its idempotency key. Expect the change set accepted once, and the outcome returned ([FDS-COLLAB.ACCEPT-01](../FDS/COLLAB.ACCEPT.md)).
