---
version: 1
status: draft
title: Submit a change set
relationships:
  refine:
  - HLR-COLLAB.CHANGESET-01
  - HLR-COLLAB.CONCURRENT-01
coverage:
  verify:
  - TC
---

An author groups edits into a change set and submits it.

**Actor:** an author, a human user.

**Main flow:**

1. The author starts a change set, describing its purpose.
2. The author makes the edits ([UC-EDIT.ARTIFACT-02](EDIT.ARTIFACT.md)).
3. The author submits the change set.
4. The change set gets the approvals that the project requires ([UC-COLLAB.REVIEW-01](COLLAB.REVIEW.md)), and reqman accepts it, applying all its edits at once.

**Alternative flows:**

- At step 4, a change set accepted since the author started theirs altered one of the same artifacts. reqman asks the author to reconcile the two, showing the artifact as each change set left it and as it was before both. The author writes the reconciled artifact, and the change set goes on.
- At step 4, the change sets accepted meanwhile altered other artifacts only. reqman accepts the change set without reconciliation, updating its references to the artifacts that took new versions meanwhile.
- At step 4, one edit cannot be applied. reqman applies none, and tells the author which edit failed.
- At step 4, a reviewer rejects the change set. None of its edits is applied.

**Outcome:** the change set is accepted or rejected as a whole, and no edit made concurrently is lost.
