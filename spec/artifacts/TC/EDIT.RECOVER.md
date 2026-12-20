---
version: 1
status: draft
title: Resuming and undoing an edit
relationships:
  verify:
  - UC-EDIT.RECOVER-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance; client, for the unsaved edits.

**Setup:** the sample project, with an artifact to which artifacts in three files refer.

**Steps:**

1. Main flow, steps 1 and 2: edit two artifacts, close the client without saving, and open it again. Expect it to tell of two unsaved edits, and to list both.
2. Main flow, steps 3 and 4: open the first, expect it as it was left, and save it. Expect its next version, and the references in three files at that version. Open the second, and discard it. Expect no edit listed.
3. Main flow, step 5: undo the edit. Expect the files byte for byte as they were before it, and the edit named.
4. Main flow, step 6: undo the edit before it, and make it again. Expect the files as they were before this step.
5. First alternative flow: with an unsaved edit of one user kept, open the project in the same client as another user. Expect no unsaved edit listed.
6. Second alternative flow: change the artifact of an unsaved edit in its file, then save the edit. Expect it refused, and both texts shown.
7. Third alternative flow: save an edit, change one of its files, and undo it. Expect the undoing refused, the file named, and no file changed.
