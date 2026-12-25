---
version: 1
status: draft
title: Help of the running release
relationships:
  deriveReqt:
  - HLR-EDIT.HELP-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall take the help that a client shows from the release that runs the client.

The help describes what that release does, names it, and reads without a connection to any network ([HLR-ARCH.STANDALONE-01](../HLR/ARCH.STANDALONE.md)).

*Rationale:* a help that a network brings describes the latest release, not the one installed, and fails where the network does.
