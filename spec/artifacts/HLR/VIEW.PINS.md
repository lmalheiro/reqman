---
version: 1
status: draft
title: Pinned artifacts and sections
coverage:
  refine:
  - UC-VIEW.RETURN-01: Show a reader pinning the artifacts and sections that they come back to, reaching them by their pins, and removing a pin.
  deriveReqt:
  - FRE-VIEW.PIN-01: Settle how a user pins what a client displays, and what a pin shows of it.
  - FRE-VIEW.UNPIN-01: Let a user remove a pin, by a mark of its own.
  - FRE-VIEW.PINBAR-01: "Settle how much room the pins take: one line, and none while there is no pin."
  - FRE-VIEW.PINKEPT-01: Settle how long pins last, and whose they are.
---

reqman shall keep in view, in a client, a pin for each artifact and each narrative section that a human user pins, which displays that artifact or section when the user selects it.

A pin stays in view whatever the client displays.

*Rationale:* the stakeholder asks for quick references to requirements and sections that take little room: buttons that lead to them, each with a small cross that removes it, and a button that adds the one at hand. A reader comes back many times to a few artifacts and sections while they read or edit others, and a history of visits ([HLR-VIEW.VISITS-01](VIEW.VISITS.md)) loses them as it grows.
