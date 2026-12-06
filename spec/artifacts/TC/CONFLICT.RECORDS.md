---
version: 1
status: draft
title: Candidates, conflicts, decisions
relationships:
  verify:
  - FRE-CONFLICT.REPORTED-01
  - FRE-CONFLICT.DISMISS-01
  - FRE-CONFLICT.RESOLVE-01
  - FRE-CONFLICT.CLOSE-01
coverage:
  satisfy:
  - IMP
---

**Method:** API.

**Steps:**

1. As a user, report a candidate with a reason. Expect it recorded with its two artifacts and their versions, the user and the reason; and a candidate that a check detects recorded with the check as its reporter ([FRE-CONFLICT.REPORTED-01](../FRE/CONFLICT.REPORTED.md)).
2. Dismiss a candidate that a check detects, and request the checks. Expect it unreported. Give one of its artifacts a new version, and expect it reported again ([FRE-CONFLICT.DISMISS-01](../FRE/CONFLICT.DISMISS.md)).
3. Resolve one conflict with a change set, and another with a decision and its reasons. Expect each resolution with its user, its time, and its change set or decision ([FRE-CONFLICT.RESOLVE-01](../FRE/CONFLICT.RESOLVE.md)).
4. Resolve a conflict with a change set under review. Expect the conflict open while the change set is under review, and still open if it is rejected; resolve it with another that is accepted, and expect it closed ([FRE-CONFLICT.CLOSE-01](../FRE/CONFLICT.CLOSE.md)).
