---
version: 1
status: draft
title: Open items derived from records
relationships:
  verify:
  - FDS-MODEL.OPENITEMS-02
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library; API.

**Steps:**

1. Record a finding, then a resolution of it. Expect it open, then closed. Do the same with a thread, then reopen it. Expect the thread open again ([FDS-MODEL.OPENITEMS-02](../FDS/MODEL.OPENITEMS.md)).
2. Record a confirmed conflict, then a resolution that names a change set still under review. Expect the conflict open until that change set is accepted, and closed after ([FDS-MODEL.OPENITEMS-02](../FDS/MODEL.OPENITEMS.md)).
3. On two branches, write two records that follow the same finding, then merge the branches. Expect one state, that of the later record by time, and by identifier at equal times ([FDS-MODEL.OPENITEMS-02](../FDS/MODEL.OPENITEMS.md)).
4. Dismiss a candidate conflict that a check detects. Expect it left out of the next check, and reported again once one of its two artifacts has a new version ([FDS-MODEL.OPENITEMS-02](../FDS/MODEL.OPENITEMS.md)).
5. After the steps above, build the open items again from every record of the project. Expect them equal to the service's index ([FDS-MODEL.OPENITEMS-02](../FDS/MODEL.OPENITEMS.md)).
6. In the bootstrap release, write a record in the working tree. Expect it shown to its author at once, and counted by the CI check of the change that carries it ([FDS-MODEL.OPENITEMS-02](../FDS/MODEL.OPENITEMS.md)).
