---
version: 1
status: draft
title: Debian package for Debian 13
relationships:
  deriveReqt:
  - HLR-ARCH.DEBIAN-01
  - ADR-ARCH.CLIENTS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The reqman development project shall publish, with each release of reqman, a Debian package of the desktop client that installs on Debian 13 with packages of the Debian 13 archive alone.

*Rationale:* [HLR-ARCH.DEBIAN-01](../HLR/ARCH.DEBIAN.md) names Debian 13. A package that the system's own archive completes installs and updates as the system's other software does. Tauri builds Debian packages, and WebKitGTK, the web view it needs, is in Debian 13's archive ([ADR-ARCH.CLIENTS-01](../ADR/ARCH.CLIENTS.md)).
