---
version: 1
status: draft
title: Reviewing a change set
relationships:
  verify:
  - UC-COLLAB.REVIEW-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** the sample project, which requires two approvals, and a change set of forty artifacts that an agent wrote for an author.

**Steps:**

1. Main flow, steps 1 and 2: open the change set. Expect its artifacts, the most abstract first, each with the differences of its text, apart from the changes of its status, relationships and obligations, with the breaches the change set brings into it, and with the dependents it would make suspect.
2. Main flow, steps 3 and 4: request changes to two artifacts, with reasons, then alter the change set as the author. Expect the request recorded, and the reviewer's earlier verdict lapsed.
3. Main flow, step 5: approve as the user for whom the agent acted. Expect the approval not counted among the two that the project requires. Approve as two other reviewers. Expect the change set accepted.
4. Alternative flow at step 3: reject the change set. Expect it rejected, with none of its edits applied.
