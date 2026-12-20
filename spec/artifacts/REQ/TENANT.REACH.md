---
version: 1
status: draft
title: Nothing else within reach
relationships:
  deriveReqt:
  - HLR-TENANT.REMOTE-01
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

reqman shall keep every file of a workstation from the people whom its user lets in, other than the files of the specification and those that the system installs for all its users.

The files of the specification are those from which its document is built: what lies in the directory of the main file or below it, and with the LaTeX packages of its repository, but for hidden files.

*Rationale:* [HLR-TENANT.REMOTE-01](../HLR/TENANT.REMOTE.md) gives people a specification, and a workstation holds keys, messages and other projects as well. An author writes LaTeX, in which an input names any file, and which is a program once LaTeX draws it ([REQ-INTEROP.SANDBOX-01](INTEROP.SANDBOX.md)).
