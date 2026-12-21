---
version: 1
status: draft
title: Pins in a single line
relationships:
  deriveReqt:
  - HLR-VIEW.PINS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall show a client's pins in a single line, in the order in which they were pinned, that takes no room while the client has no pin.

Pins that do not fit the line scroll along it.

*Rationale:* the stakeholder asks for pins that take little room. The graph and the text need it more, all the more on a phone ([HLR-ARCH.PHONE-01](../HLR/ARCH.PHONE.md)).
