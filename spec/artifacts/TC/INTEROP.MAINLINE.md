---
version: 2
status: draft
title: Change sets from the main line
relationships:
  verify:
  - FDS-INTEROP.MAINLINE-02
  - FRE-COLLAB.ATOMIC-01
  - FRE-COLLAB.RECORD-01
coverage:
  satisfy:
  - IMP
---

**Method:** API, with the bootstrap release and a repository whose origin is in the fixtures.

**Steps:**

1. Push to the origin's main line a merged pull request of two commits, a squashed merge, and a commit made on the main line. Expect three change sets, each with the differences between its commit and the commit's first parent ([FDS-INTEROP.MAINLINE-02](../FDS/INTEROP.MAINLINE.md)).
2. Expect each with the authors of its commits, its commit's message, the time of its earliest commit and that of its commit on the main line, and the one whose co-author the project lists as an agent as an agent's change set ([FDS-INTEROP.MAINLINE-02](../FDS/INTEROP.MAINLINE.md), [FRE-COLLAB.RECORD-01](../FRE/COLLAB.RECORD.md)).
3. As an agent, submit through the service a draft whose third edit cannot be applied, then one whose edits can. Expect nothing committed for the first, and the failed edit named; and, for the second, a commit on a pushed branch, with the user as author and the agent as co-author, under the name and version it declared ([FDS-INTEROP.MAINLINE-02](../FDS/INTEROP.MAINLINE.md), [FRE-COLLAB.ATOMIC-01](../FRE/COLLAB.ATOMIC.md)).
4. Merge to the main line a pull request whose commits an agent alone authored. Expect an agent's change set, on behalf of the author of the merge commit ([FDS-INTEROP.MAINLINE-02](../FDS/INTEROP.MAINLINE.md)).
5. Commit to a branch that the origin's main line does not hold. Expect no change set ([FDS-INTEROP.MAINLINE-02](../FDS/INTEROP.MAINLINE.md)).
6. Request an earlier version of an artifact. Expect it read from the commit that produced it ([FDS-INTEROP.MAINLINE-02](../FDS/INTEROP.MAINLINE.md)).
7. Drop the store's index of change sets and open the project. Expect the index built again from the main line, equal to the one dropped. Then rewrite the origin's main line before the last commit taken, and expect the index built again and the user told ([FDS-INTEROP.MAINLINE-02](../FDS/INTEROP.MAINLINE.md)).
