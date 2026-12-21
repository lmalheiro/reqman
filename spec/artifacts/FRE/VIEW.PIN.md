---
version: 1
status: draft
title: Pinning what is displayed
relationships:
  deriveReqt:
  - HLR-VIEW.PINS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user pins the artifact or the narrative section that a client displays, reqman shall add a pin of it to the client's pins.

The panel that displays an artifact, the form of one or a section offers to pin it. A pin names an artifact by its identifier, with the colour of its type, and a section by its title, and selecting it displays them ([HLR-VIEW.NAVIGATE-01](../HLR/VIEW.NAVIGATE.md)).

*Rationale:* the stakeholder asks for a button, where an artifact or a section is displayed, that adds its pin.
