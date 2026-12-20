---
version: 2
status: draft
title: Keeping two copies in step
relationships:
  verify:
  - FRE-INTEROP.SYNCORDER-01
  - FRE-INTEROP.SYNCCLASH-01
  - FRE-INTEROP.SYNCSTATE-01
  - FDS-INTEROP.SYNC-02
coverage:
  satisfy:
  - IMP
---

**Method:** API, with two instances, and with a code host in the fixtures.

**Steps:**

1. Accept three change sets in the service. Expect three commits on the main line, in the order of acceptance, each naming its change set's author, its agents as co-authors, and its identifier ([FRE-INTEROP.SYNCORDER-01](../FRE/INTEROP.SYNCORDER.md), [FDS-INTEROP.SYNC-02](../FDS/INTEROP.SYNC.md)).
2. Push a commit to the origin. Expect it taken in as a change set; and the commits that reqman wrote not taken in again ([FDS-INTEROP.SYNC-02](../FDS/INTEROP.SYNC.md)).
3. Push to the origin between the worker's fetch and its push. Expect the push to fail, the new commit taken in, then the push to succeed, each change crossing in the order of its acceptance ([FRE-INTEROP.SYNCORDER-01](../FRE/INTEROP.SYNCORDER.md)).
4. Alter one artifact in the service and at the origin before either change crosses. Expect neither carried, and a reconciliation opened; reconcile, and expect both copies in step ([FRE-INTEROP.SYNCCLASH-01](../FRE/INTEROP.SYNCCLASH.md)).
5. Alter two artifacts of one file, one in the service and one at the origin, before either change crosses. Expect both changes in both copies, and the file's comments kept ([FDS-INTEROP.SYNC-02](../FDS/INTEROP.SYNC.md)).
6. With changes waiting in each direction, request the copies' state. Expect them not in step, with the waiting change sets listed by direction ([FRE-INTEROP.SYNCSTATE-01](../FRE/INTEROP.SYNCSTATE.md)).
7. Stop the instance that holds the project's lease. Expect the other to take the lease and carry the waiting changes, and one worker per project at a time ([FDS-INTEROP.SYNC-02](../FDS/INTEROP.SYNC.md)).
