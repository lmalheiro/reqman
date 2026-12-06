---
version: 2
status: draft
title: Suspect marks and their reviews
relationships:
  verify:
  - FRE-IMPACT.MARK-02
  - FRE-IMPACT.REVIEWREC-01
  - FRE-IMPACT.PROPOSE-01
  - FRE-IMPACT.PROPOSED-01
  - FRE-IMPACT.REMOVAL-02
  - FDS-IMPACT.MARKS-01
coverage:
  satisfy:
  - IMP
---

**Method:** API; crate tests of the core library.

**Setup:** the artifacts of [TC-IMPACT.TRAVERSE-02](IMPACT.TRAVERSE.md), all accepted.

**Steps:**

1. Accept a change set that alters A. Expect a mark on B and on E, each with A, its versions before and after, and the change set; then alter A again, and expect a second mark on each ([FRE-IMPACT.MARK-02](../FRE/IMPACT.MARK.md), [FDS-IMPACT.MARKS-01](../FDS/IMPACT.MARKS.md)).
2. Accept a third alteration of A; then, as a human user, review B as still holding, answering the second. Expect B's first two marks cleared and its third kept, and the review recorded with its reviewer, its time and its verdict ([FRE-IMPACT.MARK-02](../FRE/IMPACT.MARK.md), [FRE-IMPACT.REVIEWREC-01](../FRE/IMPACT.REVIEWREC.md), [FDS-IMPACT.MARKS-01](../FDS/IMPACT.MARKS.md)).
3. Attach to E a change set that revises it. Expect the change set shown with E, naming the alteration that it answers ([FRE-IMPACT.PROPOSE-01](../FRE/IMPACT.PROPOSE.md)).
4. Accept the attached change set. Expect a review of E recorded that revises it with that change set, and E's dependents marked ([FRE-IMPACT.PROPOSED-01](../FRE/IMPACT.PROPOSED.md), [FRE-IMPACT.REVIEWREC-01](../FRE/IMPACT.REVIEWREC.md)).
5. As an agent, review an accepted dependent. Expect its mark kept until a human user approves the review ([FDS-IMPACT.MARKS-01](../FDS/IMPACT.MARKS.md)).
6. Accept a change set that deprecates A. Expect a new mark on B and on E, naming the deprecation ([FRE-IMPACT.REMOVAL-02](../FRE/IMPACT.REMOVAL.md), [FDS-IMPACT.MARKS-01](../FDS/IMPACT.MARKS.md)).
7. Build the open marks again from the log and the reviews. Expect them equal to the service's index, and, in the bootstrap release, to those derived from the main line and the review files ([FDS-IMPACT.MARKS-01](../FDS/IMPACT.MARKS.md)).
