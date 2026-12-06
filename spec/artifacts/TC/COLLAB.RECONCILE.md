---
version: 1
status: draft
title: Reconciling change sets
relationships:
  verify:
  - FRE-COLLAB.PERARTIFACT-01
  - FRE-COLLAB.THREEWAY-01
  - FDS-COLLAB.REVIEW-02
coverage:
  satisfy:
  - IMP
---

**Method:** API.

**Setup:** two drafts started at the same position of the log: X, which alters artifacts A and B and section S, and Y, which alters B, C and S.

**Steps:**

1. Read Y. Expect the position at which it started, the version from which each edit started, and a revision that changes with each edit ([FDS-COLLAB.REVIEW-02](../FDS/COLLAB.REVIEW.md)).
2. Accept X. Expect B and S, and not C, marked in Y for reconciliation ([FRE-COLLAB.PERARTIFACT-01](../FRE/COLLAB.PERARTIFACT.md)).
3. Reconcile B. Expect it shown as it started, as X left it, and as Y leaves it; edit Y's version, and expect it to start from X's ([FRE-COLLAB.THREEWAY-01](../FRE/COLLAB.THREEWAY.md), [FDS-COLLAB.REVIEW-02](../FDS/COLLAB.REVIEW.md)).
4. In the bootstrap release, start a draft and submit it. Expect a branch of the user's clone, a commit of the edits with the user as its author, and the branch pushed ([FDS-COLLAB.REVIEW-02](../FDS/COLLAB.REVIEW.md)).
