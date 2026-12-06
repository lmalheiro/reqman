---
version: 1
status: draft
title: Discussing an artifact
relationships:
  verify:
  - UC-COLLAB.DISCUSS-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Steps:**

1. Main flow, step 1: as a reviewer, start a thread on an artifact, mentioning its author. Expect the author notified.
2. Main flow, step 2: reply as the author, then as an agent. Expect both replies in the thread.
3. Main flow, step 3: give the artifact a new version. Expect the thread with it, each message marked with the version on which it was posted.
4. Main flow, step 4: resolve the thread. Expect it resolved.
5. Alternative flow at step 1: start a thread on a change set. Expect it on the change set.
6. Alternative flow after step 4: reopen the thread. Expect it open.
