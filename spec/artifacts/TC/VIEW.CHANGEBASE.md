---
version: 1
status: draft
title: Knowing what is compared
relationships:
  verify:
  - FRE-VIEW.CHANGEBASE-01
  - FDS-VIEW.CHANGEBASE-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, with the editor on a workstation.

**Setup:** a repository that holds the sample project on its main line, with a copy of the main line fetched from its origin, open in the editor.

**Steps:**

1. On the main line, as fetched: expect the top of the page to name the branch since the main line, and its sheet to give the commit checked out as the base, with no commit on either side.
2. Create a branch, commit an altered artifact on it, and alter a second without committing. Expect the branch named since the main line, at the same base; the sheet to count one commit of the branch and to say that the files are compared as they stand; and both artifacts marked as altered ([FRE-VIEW.CHANGEBASE-01](../FRE/VIEW.CHANGEBASE.md)).
3. Commit on the main line of the origin, and fetch it. Expect the same base, and the sheet to count one commit of the main line, which the comparison leaves out.
4. Check out a commit rather than a branch. Expect the commit named in place of the branch.
5. Open a specification outside any repository. Expect the top of the page to say that nothing is compared, and no edit to make a new version.
