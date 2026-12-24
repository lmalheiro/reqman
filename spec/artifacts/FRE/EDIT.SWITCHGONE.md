---
version: 1
status: draft
title: Gone from the list
relationships:
  deriveReqt:
  - HLR-EDIT.SWITCH-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a specification that a human user chooses among those opened last cannot be opened, THEN reqman shall take it off that list, naming the reason why it cannot be opened.

The specification on display stays as it was.

*Rationale:* a specification moves or goes with its directory. Kept on the list, it would fail at each choice; taken off silently, it would leave the user wondering where it went.
