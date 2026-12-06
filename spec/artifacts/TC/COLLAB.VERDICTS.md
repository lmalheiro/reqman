---
version: 1
status: draft
title: Verdicts and approvals
relationships:
  verify:
  - FRE-COLLAB.VERDICT-01
  - FRE-COLLAB.REAPPROVE-01
  - FDS-COLLAB.REVIEW-02
coverage:
  satisfy:
  - IMP
---

**Method:** API.

**Steps:**

1. As three reviewers, approve one change set, request changes to another with reasons, and reject a third. Expect each verdict recorded, the approval naming the revision approved, and the third change set ended ([FRE-COLLAB.VERDICT-01](../FRE/COLLAB.VERDICT.md), [FDS-COLLAB.REVIEW-02](../FDS/COLLAB.REVIEW.md)).
2. Change an edit of the approved change set. Expect the approval no longer counted, and counted again once the reviewer approves the new revision ([FRE-COLLAB.REAPPROVE-01](../FRE/COLLAB.REAPPROVE.md), [FDS-COLLAB.REVIEW-02](../FDS/COLLAB.REVIEW.md)).
