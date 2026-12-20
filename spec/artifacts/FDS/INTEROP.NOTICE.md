---
version: 1
status: draft
title: Noticing changed files
relationships:
  satisfy:
  - ADR-ARCH.STORAGE-03
  trace:
  - FDS-INTEROP.READ-01
  - SDS-ARCH.WORKSTATION-03
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

On a workstation, the service displays a specification as its files hold it, whoever changes them ([ADR-ARCH.STORAGE-03](../ADR/ARCH.STORAGE.md)).

**Steps:**

1. When it reads a specification, the service notes the time and the length of each file that it read, of the project file, and of the repository's records of its main line and of the branch at hand.
2. Every two seconds while a client has the specification open, and before each edit, it compares them with the files. If one differs, it reads the specification again ([FDS-INTEROP.READ-01](INTEROP.READ.md)).
3. If the specification now says something else, its revision goes up, and each client loads the index anew. What a user has open, and their unsaved edits, stay.
4. The source code is read again when the user asks for it, since a repository holds too much of it to compare so often.

**Failures:** if the files can no longer be read, the client goes on displaying the last state that could be, says why with the file and the line, and writes no edit until they can be read again.
