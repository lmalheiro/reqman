---
version: 1
status: draft
title: Keeping and undoing edits
relationships:
  verify:
  - FRE-EDIT.KEPTLIST-01
  - FRE-EDIT.KEPTOWN-01
  - FRE-EDIT.UNDODEPTH-01
  - FRE-EDIT.REDO-01
  - FRE-EDIT.UNDOGUARD-01
  - FDS-EDIT.KEEP-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, for the unsaved edits; API, for the undoing.

**Steps:**

1. Make unsaved edits of two artifacts and of a new one, and load the page again. Expect the three listed, and each open for editing as it was left ([FRE-EDIT.KEPTLIST-01](../FRE/EDIT.KEPTLIST.md)). Save one, discard another, and load the page again. Expect the third alone ([FDS-EDIT.KEEP-01](../FDS/EDIT.KEEP.md)).
2. In a service that several people share, sign in as a second author in the same browser. Expect none of the first one's unsaved edits, and expect them back once the first signs in again ([FRE-EDIT.KEPTOWN-01](../FRE/EDIT.KEPTOWN.md)).
3. Save a hundred and one edits, and undo as long as reqman lets you. Expect a hundred undone, the latest first, and the files as the first edit left them ([FRE-EDIT.UNDODEPTH-01](../FRE/EDIT.UNDODEPTH.md)).
4. Make the last of them again, and expect what it wrote. Save another edit, and expect none to make again ([FRE-EDIT.REDO-01](../FRE/EDIT.REDO.md)).
5. Save an edit that changes two files, change one of them with another program, and undo. Expect a refusal that names the file, and neither changed ([FRE-EDIT.UNDOGUARD-01](../FRE/EDIT.UNDOGUARD.md)).
6. As two authors in turn, save an edit each, and undo as the first one. Expect the first one's edit undone, and the second one's kept ([FDS-EDIT.KEEP-01](../FDS/EDIT.KEEP.md)).
