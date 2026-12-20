---
version: 1
status: draft
title: Unsaved edits kept
coverage:
  refine:
  - UC-EDIT.RECOVER-01: Show an author who was interrupted coming back to the edits that they had not saved.
  deriveReqt:
  - FRE-EDIT.KEPTLIST-01: Let the author see which unsaved edits a client holds, and go to each.
  - FRE-EDIT.KEPTOWN-01: "Settle to whom a client shows the unsaved edits that it keeps: to the user who made them, and to nobody else."
---

IF a client stops while it holds an unsaved edit, THEN reqman shall show the edit again, as its user left it, when that user next opens the project in the client.

An edit is unsaved as long as the client alone holds it: no change set, and no file of the repository, has it yet.

*Rationale:* a browser closes a page, a workstation restarts, a session ends. An author who has written for an hour must not lose that hour to it.
