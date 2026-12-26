---
version: 3
status: draft
title: Traversing to the dependents
relationships:
  verify:
  - FRE-IMPACT.PENDING-01
  - FRE-IMPACT.REMOVAL-02
  - FRE-IMPACT.CODEREACH-01
  - FRE-IMPACT.CITEDETAIL-01
  - FDS-IMPACT.TRAVERSE-02
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library; API.

**Setup:** artifacts A to E and X, where D derives from C, C from B and B from A; E is in conflict with A; and X is reached from A by two chains, of three and of four relationships, through artifacts of their own; and source code that cites A in two comments, at an earlier version and by a key that it had before a rename, B by a test name, and C by a marker.

**Steps:**

1. Request, to a depth of two, the impact of a change set still being written that alters A. Expect B, E and the first artifact of each of X's chains at depth one, C and the second of each at depth two, and neither D nor X ([FRE-IMPACT.PENDING-01](../FRE/IMPACT.PENDING.md), [FDS-IMPACT.TRAVERSE-02](../FDS/IMPACT.TRAVERSE.md)).
2. Request it to the depth of X. Expect X with the shorter of its two chains, and the same chains in each of ten runs ([FDS-IMPACT.TRAVERSE-02](../FDS/IMPACT.TRAVERSE.md)).
3. Expect the citations of A, B and C, each with its file and line, its kind and the version it cites ([FRE-IMPACT.CODEREACH-01](../FRE/IMPACT.CODEREACH.md), [FRE-IMPACT.CITEDETAIL-01](../FRE/IMPACT.CITEDETAIL.md), [FDS-IMPACT.TRAVERSE-02](../FDS/IMPACT.TRAVERSE.md)).
4. Request the impact of a change set that removes A, and of one that deprecates it. Expect the dependents of step 1 ([FRE-IMPACT.REMOVAL-02](../FRE/IMPACT.REMOVAL.md)).
5. Request the impact of a change set that alters one artifact of a specification of 100,000 artifacts. Expect only the artifacts reached and their relationships read ([FDS-IMPACT.TRAVERSE-02](../FDS/IMPACT.TRAVERSE.md)).
