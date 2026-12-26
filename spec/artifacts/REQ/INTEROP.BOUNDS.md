---
version: 1
status: draft
title: No file opened outside the project
relationships:
  deriveReqt:
  - HLR-TENANT.ISOLATION-01
  - ADR-INTEROP.FORMAT-03
  - ADR-ARCH.STORAGE-03
  trace:
  - REQ-TENANT.REACH-01
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

IF a name in a file of a project, or a link among the project's files, leads out of the project's directory, THEN reqman shall open no file under that name.

The project's directory is the root of the Git repository that holds the specification or, where none does, the directory that the user opens, by itself or by its main file. What Git keeps for the repository, in `.git`, is no file of the project.

*Rationale:* [ADR-INTEROP.FORMAT-03](../ADR/INTEROP.FORMAT.md) has reqman follow the inputs of a document, and [ADR-ARCH.STORAGE-03](../ADR/ARCH.STORAGE.md) has it read and write the files of a repository, which anybody may have prepared. A clone brings links too, and a link can lead to any file of the user's. Where reqman reads through one, that file becomes a part of what the project shows and publishes. Where it writes through one, the user loses the file, or finds in it what somebody else wrote. Who opens a specification has not looked for links in it. What LaTeX opens as it draws is the matter of [REQ-INTEROP.SANDBOX-01](INTEROP.SANDBOX.md).
