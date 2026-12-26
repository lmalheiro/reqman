---
version: 1
status: draft
title: Licences of what a package holds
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

The reqman development project shall include, in each package of reqman, the licence of each work of others that the package holds.

The works of others are the programs that reqman runs, the libraries that these load, and the libraries compiled into reqman's own programs and into its page. What the system's package manager installs beside a package is not in the package, and brings its own licence ([REQ-ARCH.DEBPKG-01](ARCH.DEBPKG.md)).

*Rationale:* [HLR-ARCH.STANDALONE-01](../HLR/ARCH.STANDALONE.md) has a package bring everything that reqman needs, and [ADR-ARCH.INSTALL-01](../ADR/ARCH.INSTALL.md) has the installer for Windows hold the programs themselves. Their authors let others hand them on, nearly all on the condition that the licence goes with them.
