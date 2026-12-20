---
version: 1
status: draft
title: Changed files noticed
relationships:
  verify:
  - FRE-INTEROP.NOTICED-01
  - FDS-INTEROP.NOTICE-01
coverage:
  satisfy:
  - IMP
---

**Method:** API; client, for the unsaved edit.

**Steps:**

1. With a specification open in a client, change the title of an artifact in its file with a text editor. Expect the client to display the new title within five seconds, without a request of its user ([FRE-INTEROP.NOTICED-01](../FRE/INTEROP.NOTICED.md)).
2. Do the same while the client holds an unsaved edit of that artifact, and of another one. Expect both edits as they were left ([FRE-INTEROP.NOTICED-01](../FRE/INTEROP.NOTICED.md)).
3. Write an environment that does not end into a file. Expect the client to display the last state that could be read, with the file and the line, and an edit refused. Correct the file, and expect the client to display it ([FDS-INTEROP.NOTICE-01](../FDS/INTEROP.NOTICE.md)).
4. Commit on the main line, so that the specification differs from it no longer. Expect the client to show no changes ([FDS-INTEROP.NOTICE-01](../FDS/INTEROP.NOTICE.md)).
5. Write a file again with the bytes that it holds. Expect the revision unchanged ([FDS-INTEROP.NOTICE-01](../FDS/INTEROP.NOTICE.md)).
