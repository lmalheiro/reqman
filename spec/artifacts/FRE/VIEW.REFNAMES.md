---
version: 1
status: draft
title: References read as names
relationships:
  deriveReqt:
  - HLR-VIEW.READ-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a client displays a text that refers to a figure, a table or a section, reqman shall show the reference as the opening words of that one's caption or title, as a link that displays it.

*Rationale:* a client displays one artifact or one section at a time. The number that a figure has in the printed document says nothing there, and changes with each figure added before it.
