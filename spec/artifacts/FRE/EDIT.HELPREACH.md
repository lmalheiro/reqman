---
version: 1
status: draft
title: Help within reach
relationships:
  deriveReqt:
  - HLR-EDIT.HELP-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHILE a client displays a specification, reqman shall let a human user open the client's help with a single action, without closing what that user has open.

Every client offers the help, to every user, a reader signed in to a shared editor included. An unsaved edit stays in its form as the user left it, and the user goes back to it when the help closes.

*Rationale:* an author looks something up in the middle of an edit. A help that closes the edit, or that lies in another program, costs them the edit or their place.
