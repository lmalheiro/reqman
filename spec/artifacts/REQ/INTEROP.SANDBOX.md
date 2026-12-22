---
version: 1
status: draft
title: LaTeX in a sandbox
relationships:
  deriveReqt:
  - HLR-TENANT.ISOLATION-01
  - ADR-INTEROP.FORMAT-03
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

reqman shall run LaTeX on a specification with read access to the files of that specification and of the TeX installation, with write access to a directory made for the run, and with no other access to the machine or to the network.

*Rationale:* [ADR-INTEROP.FORMAT-03](../ADR/INTEROP.FORMAT.md) has LaTeX set what reqman publishes and draws. TeX is a programming language: the macros of a document can read files, write them, and have other programs run. Who opens a specification has not read all its macros, and a service that serves several accounts runs the documents of each ([HLR-TENANT.ISOLATION-01](../HLR/TENANT.ISOLATION.md)).
