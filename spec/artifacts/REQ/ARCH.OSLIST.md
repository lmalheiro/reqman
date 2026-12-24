---
version: 1
status: draft
title: Supported desktop systems
relationships:
  deriveReqt:
  - HLR-ARCH.PLATFORMS-01
  - ADR-ARCH.CLIENTS-01
  - HLR-ARCH.STANDALONE-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The desktop client shall run on each operating system listed below, on the processors named:

- Debian 13 and later releases of Debian, and Ubuntu 24.04 LTS and later long-term releases of Ubuntu, on x86-64 and 64-bit ARM processors;
- macOS 14 and later, on Apple silicon;
- Windows 11, on x86-64 processors.

*Rationale:* [HLR-ARCH.PLATFORMS-01](../HLR/ARCH.PLATFORMS.md) leaves the distributions and versions to the derived requirements. The list is an assumed answer ([Open Questions](../../sections/introduction.open-questions.md)): releases that their makers support, with Debian 13 among them ([HLR-ARCH.DEBIAN-01](../HLR/ARCH.DEBIAN.md)), on which the web views that Tauri uses run ([ADR-ARCH.CLIENTS-01](../ADR/ARCH.CLIENTS.md)).
