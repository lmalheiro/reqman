---
version: 1
status: draft
title: No program of the specification
relationships:
  deriveReqt:
  - HLR-VIEW.BUILD-01
  - ADR-VIEW.BUILD-01
  trace:
  - REQ-INTEROP.SANDBOX-01
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

WHILE reqman builds the PDF of a specification, reqman shall run no program that lies in the repository of the specification or that a file of the repository names.

A script is a program here, and so is the build file of `latexmk`. The macros of LaTeX are none: [REQ-INTEROP.SANDBOX-01](INTEROP.SANDBOX.md) bounds them.

*Rationale:* a specification may come from people whom its user does not know. Who builds its PDF outside reqman runs the programs that came with it, with all the rights of the user, and seldom reads them first. The programs of reqman's installation make the same document ([ADR-VIEW.BUILD-01](../ADR/VIEW.BUILD.md)).
