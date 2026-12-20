---
version: 1
status: draft
title: Resume an edit, and undo one
relationships:
  refine:
  - HLR-EDIT.KEPT-01
  - HLR-EDIT.UNDO-01
coverage:
  verify:
  - TC
---

An author comes back to edits that were interrupted, and later finds that one they saved was a mistake.

**Actor:** an author, a human user.

**Main flow:**

1. The author edits two artifacts, and has saved neither when the workstation restarts.
2. The author opens the project again in the same client. reqman tells that two unsaved edits are still open, and lists them.
3. The author goes to the first, finds it as they left it, completes it and saves it. The artifact takes its next version, and the references to it follow in three files.
4. The author goes to the second, and discards it.
5. The author finds that the edit they saved was wrong, and undoes it. The three files hold again what they held before, and reqman names the edit that it undid.
6. The author undoes the edit before that one too, sees that it was right, and makes it again.

**Alternative flows:**

- At step 2, another user opens the project in that client. reqman shows them none of the author's unsaved edits.
- At step 3, the artifact has changed meanwhile. reqman does not save the edit: it shows the author the artifact as it now is beside theirs, and they choose which text to go on from.
- At step 5, somebody has changed one of the three files since. reqman refuses to undo the edit, names the file, and changes none.

**Outcome:** nothing that the author wrote was lost, and nothing that they regret is left.
