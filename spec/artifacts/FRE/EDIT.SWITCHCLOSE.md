---
version: 1
status: draft
title: Specification closed
relationships:
  deriveReqt:
  - HLR-EDIT.SWITCH-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user closes the specification that reqman's desktop client displays, the client shall offer to open a specification or to start one, as at its start.

Where the user chooses neither, the client ends.

*Rationale:* a user who is done with a specification either turns to one that the list does not hold, or has nothing more to do in the client.
