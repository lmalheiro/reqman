---
version: 1
status: draft
title: Keeping and undoing edits
relationships:
  satisfy:
  - ADR-EDIT.KEEP-01
  trace:
  - FDS-EDIT.INPLACE-04
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The client keeps the edits that are not saved, and the service what undoes the ones that are ([ADR-EDIT.KEEP-01](../ADR/EDIT.KEEP.md)).

**Keeping:**

1. Half a second after the last change of an edit, and when the page closes, the client writes all its unsaved edits to the browser's storage. Each holds the artifact's key, what the files said when the edit started, and the edit as it stands. They are kept under the main file's path and, where several people share the service, the user's name.
2. When the client has loaded the specification, it opens the edits kept for it and for its user again, says how many there are, and lists them. The edit of an artifact that no longer exists becomes a new artifact.
3. An edit leaves the storage once it is saved or discarded. Discarding an edit that holds a change takes a confirmation.
4. Signing out with unsaved edits asks whether the browser keeps them ([FDS-TENANT.ENTRY-02](TENANT.ENTRY.md)).

**Undoing:**

1. When the service writes an edit ([FDS-EDIT.INPLACE-04](EDIT.INPLACE.md)), it keeps the texts of the files that the edit changes, before and after, with the name of the edit and of its author. Of more than a hundred, the oldest goes.
2. To undo, it takes the latest edit of the user who asks, compares the files with the texts after it, and writes those before it, all of them or none. To make an edit again, it does the same the other way round.
3. Saving an edit forgets those of its author that were undone.
4. The client names the edit that can be undone and the one that can be made again, and after each step displays the artifact concerned.

**Failures:** where the browser gives no storage, the page asks before it closes with an unsaved edit. Where a file has changed since, the service refuses the step, names the file, and writes nothing.

**Invariants:** undoing an edit gives each file back byte for byte what it held before. A user undoes their own edits alone.
