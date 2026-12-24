---
version: 1
status: draft
title: LaTeX with nothing else installed
relationships:
  deriveReqt:
  - HLR-ARCH.STANDALONE-01
  - ADR-ARCH.INSTALL-01
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

reqman shall read, display and draw the LaTeX of a specification with no file other than those of its installation and those of the specification.

reqman's installation is what its package installed, with what the system's package manager installed for it, and the operating system's own files. The files of the specification are those of [REQ-TENANT.REACH-01](TENANT.REACH.md): what lies in the directory of the main file or below it, and the LaTeX packages of its repository. A LaTeX package that a specification uses, and that reqman's installation does not hold, is therefore among its files.

*Rationale:* in [HLR-ARCH.STANDALONE-01](../HLR/ARCH.STANDALONE.md), a specification's LaTeX files are all that reqman needs. reqman reads the sources without TeX ([ADR-INTEROP.FORMAT-03](../ADR/INTEROP.FORMAT.md)), but LaTeX draws the diagrams, with its packages, of which [ADR-ARCH.INSTALL-01](../ADR/ARCH.INSTALL.md) chooses those that the installation holds.
