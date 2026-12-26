---
version: 2
status: draft
title: A specification outside Git
relationships:
  satisfy:
  - REQ-ARCH.GITREPO-01
  - ADR-ARCH.STORAGE-03
  trace:
  - FDS-VIEW.CHANGEBASE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman finds the Git repository that holds a specification, and offers edits of the specification only where there is one ([REQ-ARCH.GITREPO-01](../REQ/ARCH.GITREPO.md)).

**Steps:**

1. When it opens a specification, reqman looks for the Git repository that holds the main file.
2. Without one, it tells each client that the specification is for reading alone, and why. The client offers no edit, and shows above its list that edits need a Git repository, with the directory to make one in. Where a `.git` lies beside the main file or above it, reqman adds why it can read no repository there. It advises no `git init` where that one lies in the directory to make one in, since the command would take over the settings and the hooks in it, nor where it lies nearer to the main file, since Git may still stop at it.
3. reqman refuses each request for an edit of that specification, from any client, with the same reason, before it writes anything.
4. Each time that it looks for changed files, reqman looks for a repository in the specification's directory again. Once one holds the main file, as after `git init` there, it offers edits, without a restart.

**Invariants:** reading, drawing, downloading and the checks of the files as they stand need no repository.
