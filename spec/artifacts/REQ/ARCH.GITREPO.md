---
version: 1
status: draft
title: Edits only in a Git repository
relationships:
  deriveReqt:
  - HLR-ARCH.STANDALONE-01
  - ADR-ARCH.STORAGE-03
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

IF the main file of the specification that a client displays lies outside a Git repository, THEN reqman shall offer the specification for reading alone, with a notice that edits need a Git repository.

*Rationale:* [HLR-ARCH.STANDALONE-01](../HLR/ARCH.STANDALONE.md) takes the specification that a user edits to be in a Git repository. reqman counts versions and changes from the repository's main line ([ADR-ARCH.STORAGE-03](../ADR/ARCH.STORAGE.md)), and the repository keeps what an edit replaces: outside one, an edit would take no version, and could not be reviewed or undone outside reqman. Reading needs no repository.
