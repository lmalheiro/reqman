---
version: 1
status: draft
title: Discuss an artifact
relationships:
  refine:
  - HLR-COLLAB.DISCUSS-01
coverage:
  verify:
  - TC
---

Users discuss an artifact in a thread until they settle a question.

**Actors:** users, human and agent.

**Main flow:**

1. A reviewer starts a thread on an artifact, asking what a term of its statement means, and mentions the artifact's author. reqman notifies the author.
2. The author replies. At the author's request, an agent posts a reply listing the other artifacts that use the term.
3. The author revises the artifact, which takes a new version. The thread stays with it, each message marked with the version on which it was posted.
4. The reviewer marks the thread resolved.

**Alternative flows:**

- At step 1, the thread is on a change set instead of an artifact.
- After step 4, the question comes back, and a user reopens the thread.

**Outcome:** the discussion stays with the artifact across its versions.
