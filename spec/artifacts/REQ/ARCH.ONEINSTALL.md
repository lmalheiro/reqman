---
version: 1
status: draft
title: One package per system
relationships:
  deriveReqt:
  - HLR-ARCH.STANDALONE-01
  - ADR-ARCH.INSTALL-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The reqman development project shall publish, with each release of reqman, for each operating system of [REQ-ARCH.OSLIST-01](ARCH.OSLIST.md), one package that installs in a single step reqman's programs and every program that they run.

Where the system's archive completes a package, as Debian's and Ubuntu's do ([REQ-ARCH.DEBPKG-01](ARCH.DEBPKG.md)), the programs that the system's package manager installs with it, in the same step, are among those that it installs.

*Rationale:* [HLR-ARCH.STANDALONE-01](../HLR/ARCH.STANDALONE.md) asks for a single install. reqman runs other programs: Git, LaTeX, and those that make LaTeX's pages pictures and lay out the domain overview ([ADR-ARCH.INSTALL-01](../ADR/ARCH.INSTALL.md)). A package that left one of them to its user would ask for a second install.
