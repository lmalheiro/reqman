---
version: 1
status: draft
title: Another specification opened
coverage:
  refine:
  - UC-EDIT.SWITCH-01: Show an author going from one specification to another and back, without losing an unsaved edit.
  deriveReqt:
  - FRE-EDIT.SWITCHIN-01: Settle where the other specification shows, and in which clients.
  - FRE-EDIT.SWITCHLAST-01: Offer the specifications that the user opened last.
  - FRE-EDIT.SWITCHGONE-01: Settle what happens where one opened last cannot be opened any more.
  - FRE-EDIT.SWITCHCLOSE-01: Settle what closing the specification on display leads to.
---

WHILE a client displays a specification, reqman shall let a human user turn that client to another specification without starting the client again.

The other specification may be one that exists, one that the user worked on lately, or a new one ([HLR-EDIT.NEWSPEC-01](EDIT.NEWSPEC.md)). The user may also close the specification on display, and choose the next one as at the client's start. The edits that the user has not saved stay theirs ([HLR-EDIT.KEPT-01](EDIT.KEPT.md)).

*Rationale:* the stakeholder's question of 24 December 2026, whether a requirement covers closing, opening and starting specifications, perhaps from a menu of the project, which would also offer the PDF. Without this requirement, a user who works on two specifications ends the client and starts it again at each turn.
