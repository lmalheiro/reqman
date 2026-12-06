---
version: 1
status: draft
title: Review a change set
relationships:
  refine:
  - HLR-COLLAB.REVIEW-01
  - HLR-COLLAB.DIGEST-01
coverage:
  verify:
  - TC
---

Reviewers review a submitted change set until it has the approvals that the project requires.

**Actors:** reviewers, human users; the author of the change set.

**Preconditions:** the project requires two approvals.

**Main flow:**

1. A reviewer opens a change set of forty artifacts that an agent wrote.
2. reqman presents it artifact by artifact, the most abstract first. For each artifact, it shows the differences of its text apart from the changes of its status, relationships and obligations, the rule breaches that the change set brings into it, and the dependents it would make suspect.
3. The reviewer requests changes to two artifacts, giving reasons.
4. The author alters the change set, and the reviewer's earlier verdict lapses.
5. Two reviewers approve the change set, neither of them its author nor the human user for whom the agent acted. reqman accepts it.

**Alternative flows:**

- At step 3, the reviewer rejects the change set instead.

**Outcome:** the change set is accepted after the review the project requires, read by artifact rather than by line.
