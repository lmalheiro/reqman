---
version: 1
status: draft
title: Submitting a change set
relationships:
  verify:
  - UC-COLLAB.SUBMIT-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Steps:**

1. Main flow: start a change set with a description, make edits, submit it, and have it approved. Expect it accepted, with all its edits applied.
2. Alternative flow, same artifact: accept another change set that alters one of the artifacts that this one alters. Expect the artifact shown as each change set left it and as it was before both; write the reconciled artifact, and expect the change set accepted.
3. Alternative flow, other artifacts: accept another change set that alters other artifacts only, giving one of them a new version. Expect this change set accepted without reconciliation, its references to that artifact updated.
4. Alternative flow, failed edit: accept a change set one of whose edits cannot be applied. Expect no edit applied, and the failed edit named.
5. Alternative flow, rejection: reject the change set. Expect no edit applied.
