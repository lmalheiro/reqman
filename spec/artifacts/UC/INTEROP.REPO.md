---
version: 1
status: draft
title: Change a spec in its repository
relationships:
  refine:
  - HLR-INTEROP.VCS-01
  - HLR-INTEROP.EXTERNAL-01
  - HLR-INTEROP.SYNC-01
coverage:
  verify:
  - TC
---

A developer changes a specification in its repository, outside reqman, as requirements as code.

**Actor:** a developer, a human user, or a coding agent.

**Main flow:**

1. The developer opens the specification's text files in a text editor, beside the code, and alters an artifact.
2. The developer runs reqman on the working copy, which gives the altered artifact its next version and updates the references to it.
3. The developer opens a pull request. Its differences hold only the lines of the altered artifact, and those of the updated references.
4. Continuous integration runs reqman's check, and reviewers review the pull request.
5. The pull request merges. reqman takes the change as one change set, with the artifact's new version and the developer as its author, in the artifact's history.

**Alternative flows:**

- At step 2, the developer forgets to run reqman. The check reports the artifact as altered without a new version, a breach that blocks by default.
- The service holds a copy of the specification, in a release after the bootstrap one. The change merged at step 5 reaches the service's copy and the clients, and a change accepted in a client reaches the repository, in the order of their acceptance. When the two copies change the same artifact before either change crosses, a user reconciles them. reqman shows whether the copies are in step.

**Outcome:** the specification lives and changes beside the code, with one history.
