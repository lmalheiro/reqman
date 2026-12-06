---
version: 1
status: draft
title: Stepping through matches
relationships:
  deriveReqt:
  - HLR-VIEW.SEARCH-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a search of the graph matches several artifacts, reqman shall let the human user step from one match to the next, bringing each into view.

An artifact matches a text when its identifier, title or body contains the text, letter case aside.
