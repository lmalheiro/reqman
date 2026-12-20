---
version: 1
status: draft
title: Drafts in the client, undo by text
relationships:
  satisfy:
  - FRE-EDIT.KEPTLIST-01
  - FRE-EDIT.KEPTOWN-01
  - FRE-EDIT.UNDODEPTH-01
  - FRE-EDIT.REDO-01
  - FRE-EDIT.UNDOGUARD-01
  trace:
  - ADR-EDIT.INPLACE-01
  - ADR-COLLAB.CHANGESETS-01
coverage:
  satisfy:
  - FDS
---

**Decision:** an edit stays in the client that it is made in until its author saves it, and a saved one is undone by giving the files back the text that they held before it.

- A moment after each change, the client writes its unsaved edits to the storage that its host gives it, under the name of the specification and of the user. It lists those of its user ([FRE-EDIT.KEPTLIST-01](../FRE/EDIT.KEPTLIST.md)), shows those of no other ([FRE-EDIT.KEPTOWN-01](../FRE/EDIT.KEPTOWN.md)), and forgets each once it is saved or discarded.
- With a change set that is being written, the service keeps, for each of its author's last hundred edits, the texts of the files that the edit wrote, as they were before it and after it. Undoing the edit writes the earlier texts ([FRE-EDIT.UNDODEPTH-01](../FRE/EDIT.UNDODEPTH.md)), and making it again the later ones ([FRE-EDIT.REDO-01](../FRE/EDIT.REDO.md)).
- It writes neither if one of the files no longer holds what the edit left in it ([FRE-EDIT.UNDOGUARD-01](../FRE/EDIT.UNDOGUARD.md)).

**Context:** [HLR-EDIT.KEPT-01](../HLR/EDIT.KEPT.md) and [HLR-EDIT.UNDO-01](../HLR/EDIT.UNDO.md). What an author is typing is incomplete most of the time: half an identifier, an open brace. What they have saved is text in a clone of the repository, where developers, agents and Git work as well.

**Alternatives:**

- Each change saved at once, as editors on the web do: nothing to keep in the client, but the clone would hold half-written artifacts, and the references would follow versions that the author never meant.
- Unsaved edits kept by the service: they would follow their author to another machine, but each pause in the typing would cross the network, and nothing would be kept while the connection is down.
- Undoing by the opposite of each edit: possible even after another change of the same file, but comments and line breaks would not come back by themselves, and a mistake in it would show to nobody.
- Undoing through Git, with a commit for each edit: nothing to keep, but the commits of a clone are its developer's own.

**Consequences:** an unsaved edit waits on the machine where it was made, and is lost with the browser's storage. Once another program has changed a file, an edit of that file is undone with Git or by hand.
