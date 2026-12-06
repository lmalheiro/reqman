---
version: 1
status: draft
title: Search on the graph
coverage:
  refine:
  - UC-VIEW.EXPLORE-01: Show the user searching the graph for a term and stepping through the artifacts that match.
  deriveReqt:
  - FRE-VIEW.MATCHES-01: Specify how the user steps from one match to the next when a search matches several artifacts, and settle that matching ignores letter case.
---

WHEN a human user searches the graph for a text, reqman shall bring into view, highlighted, the artifacts whose identifier, title or body contains that text.
