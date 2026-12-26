---
version: 1
status: draft
title: A project reaches no other machine
relationships:
  deriveReqt:
  - HLR-TENANT.ISOLATION-01
  - ADR-INTEROP.FORMAT-03
  - ADR-ARCH.STORAGE-03
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

IF a project names a place on a machine that does not hold the project, THEN reqman shall read the project without contacting that machine.

The names of a project are those in its files, its links, and the settings of its Git repository.

*Rationale:* on Windows, a path can name a file of another machine, as `\\host\share\file` does. To look for that file is enough: Windows contacts the machine and, as a rule, offers it the name of the user, with a digest from which a weak password can be guessed. Anybody may have prepared the project ([REQ-INTEROP.BOUNDS-01](INTEROP.BOUNDS.md)), and Git follows the names in the settings of a repository as it reads there ([ADR-ARCH.STORAGE-03](../ADR/ARCH.STORAGE.md)). In a service that serves several accounts, the name would be that of the service itself ([HLR-TENANT.ISOLATION-01](../HLR/TENANT.ISOLATION.md)).
