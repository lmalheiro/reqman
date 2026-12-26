---
version: 2
status: draft
title: A specification outside Git
relationships:
  verify:
  - FDS-ARCH.NOREPO-02
  - REQ-ARCH.GITREPO-01
coverage:
  satisfy:
  - IMP
---

**Method:** automated tests of the editor's session and of its page.

**Steps:**

1. Open a specification whose directory lies in no Git repository. Expect it displayed, its checks reported, and the page told that edits need a Git repository ([FDS-ARCH.NOREPO-02](../FDS/ARCH.NOREPO.md)).
2. Request the check of a draft, a save, a move and an undo. Expect each refused with that reason, and no file changed ([REQ-ARCH.GITREPO-01](../REQ/ARCH.GITREPO.md)).
3. Make an empty directory `.git` beside the main file. Open the specification by that file, and by the directory above it. Expect the reason to say each time what Git finds there, and not to advise `git init` ([FDS-ARCH.NOREPO-02](../FDS/ARCH.NOREPO.md)). Remove the directory.
4. Run `git init` in the specification's directory, and let the editor look for changed files. Expect edits offered, and a save written.
