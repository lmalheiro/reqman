---
version: 1
status: draft
title: Specifications opened lately
relationships:
  deriveReqt:
  - HLR-EDIT.SWITCH-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman's desktop client shall offer a human user the specifications that it opened last for that user, ten at most, the latest first, other than the one on display.

Each is named by its title and by the path of its main file. The list stays from one start of the client to the next.

*Rationale:* an author works on few specifications, and turns to them again and again; a dialog of files for each turn would cost them the way to the main file each time.
