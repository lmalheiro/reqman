---
version: 2
status: draft
title: Open items from records
relationships:
  satisfy:
  - ADR-MODEL.RECORDS-01
  - ADR-ARCH.STORAGE-03
  trace:
  - SDS-MODEL.STORE-03
  - SDS-INTEROP.LAYOUT-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

What is open, such as a finding, a candidate conflict, a conflict or a thread, is derived from the records, which are only ever added ([ADR-MODEL.RECORDS-01](../ADR/MODEL.RECORDS.md)).

**Steps:**

1. Writing a record: the service gives the record its identifier and time, and adds it as a row of the store or, in the bootstrap release, as a file in the working tree of the user's clone, which reaches the main line with the user's next change ([SDS-INTEROP.LAYOUT-02](../SDS/INTEROP.LAYOUT.md)). There, a review that revises its dependent by a change set, or a resolution that removes its conflict by one, is written on that change set's branch and names no change set: the change set that brings the record to the main line is the one it names. The service refuses a confirmation, a dismissal or a resolution of a conflict that an agent requests ([FRE-CONFLICT.HUMAN-01](../FRE/CONFLICT.HUMAN.md)).
2. Reading: the core library groups the records into chains, each record after the one it follows, and takes the state of each item from the latest record of its chain, by time and then by identifier. Two records that follow the same one, written on two branches, so yield one state.
3. A finding is open until a resolution follows it. A candidate conflict that a user reported is open until a confirmation or a dismissal follows it. A confirmed conflict is open until a resolution follows it that names a decision, or one that names a change set, once that change set is accepted ([FRE-CONFLICT.CLOSE-01](../FRE/CONFLICT.CLOSE.md)). A thread is open until a resolution follows it, and again after a reopening.
4. A candidate that a check detects is computed again at each check, and left out when a dismissal names its two artifacts at their current versions ([FRE-CONFLICT.DISMISS-01](../FRE/CONFLICT.DISMISS.md)).

**Invariants:** the service keeps the open items in an index, which it updates with each record, and which equals the one that reading every record of the project builds. In the bootstrap release, the service derives the open items from the records of the working tree, so that users see their own records at once, and the CI check derives them from the change's head.
