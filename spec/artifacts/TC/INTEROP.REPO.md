---
version: 1
status: draft
title: Changing a spec in its repository
relationships:
  verify:
  - UC-INTEROP.REPO-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance, with a repository and its continuous integration in the fixtures.

**Steps:**

1. Main flow, steps 1 and 2: alter an artifact's file as text, and run reqman on the working copy. Expect the artifact at its next version, and the references to it updated.
2. Main flow, steps 3 and 4: open a pull request. Expect its differences to hold only the artifact's lines and those of the updated references, and its check passed.
3. Main flow, step 5: merge it. Expect one change set, with the artifact's new version and the developer as its author, in the artifact's history.
4. Alternative flow at step 2: alter an artifact without running reqman, and open a pull request. Expect the artifact reported as altered without a new version, and the check failed.
5. Alternative flow, two copies: with the service holding a copy, merge a change to the repository and accept another in a client. Expect each in the other copy, in the order of acceptance; alter one artifact in both copies at once, and expect a reconciliation; expect the copies shown in step once both cross.
