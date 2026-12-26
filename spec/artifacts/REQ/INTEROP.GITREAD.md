---
version: 1
status: draft
title: A repository starts no program
relationships:
  deriveReqt:
  - HLR-TENANT.ISOLATION-01
  - ADR-ARCH.STORAGE-03
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

IF a Git repository holds hooks, or settings that name programs, THEN reqman shall read the repository without starting any of these programs.

*Rationale:* [ADR-ARCH.STORAGE-03](../ADR/ARCH.STORAGE.md) has reqman read a specification from its repository, which anybody may have prepared. A clone takes neither the hooks nor the settings of its origin. But a whole directory that comes in an archive or on a shared drive brings both, and so does a directory within a clone that its author laid out as a repository itself. Git starts the programs that they name as it reads there. Who opens a specification has not looked into them. On the user's machine, such a program could do whatever the user may; in a service that serves several accounts, it would reach what the others keep there ([HLR-TENANT.ISOLATION-01](../HLR/TENANT.ISOLATION.md)).
