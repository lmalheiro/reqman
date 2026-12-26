---
version: 1
status: draft
title: Source code of copyleft programs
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

The reqman development project shall give, with each release of reqman, access to the source code of each work of others that a package of the release holds under a licence that asks for it.

Such licences are those of GNU, the Mozilla Public License and the Eclipse Public License.

*Rationale:* [ADR-ARCH.INSTALL-01](../ADR/ARCH.INSTALL.md) has the installer for Windows hold Git, Poppler and pdfTeX, which are under the GNU General Public License, and Graphviz, which is under the Eclipse Public License. Each of these licences lets others hand on a built program only with its source code within reach of those who receive it.
