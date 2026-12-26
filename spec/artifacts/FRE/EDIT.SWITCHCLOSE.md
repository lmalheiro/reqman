---
version: 2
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

WHEN a human user closes the specification that reqman's desktop client displays, the client shall offer the choice between opening a specification and starting one, as at its start ([FRE-EDIT.NEWCHOICE-01](EDIT.NEWCHOICE.md)).

A user who wants neither closes the window, which ends the client.

*Rationale:* a user who is done with a specification either turns to another, or has nothing more to do in the client.
