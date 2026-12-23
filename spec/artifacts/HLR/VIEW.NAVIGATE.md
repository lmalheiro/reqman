---
version: 1
status: draft
title: Navigation between artifacts
coverage:
  refine:
  - UC-VIEW.READ-01: Show a reader going from artifact to artifact by the names that they meet, and coming back.
  deriveReqt:
  - FRE-VIEW.FOLLOW-01: "Keep the graph with the reader: an artifact opened elsewhere shows on it too."
  - FRE-VIEW.ADDRESS-01: Give each view an address, so that a reader can go back to it, keep it, or send it to somebody.
  - FRE-VIEW.KEYS-01: Let a user go between artifacts with the keyboard alone.
  - FRE-VIEW.EXTERNAL-01: Show the links of the file of external links beside the artifacts that they lead to or from.
---

WHEN a human user selects an artifact in a place where a client names it, reqman shall display that artifact.

A client names an artifact on a graph, in the text of another one, at the end of a relationship, in a list, and in the message of a breach.

*Rationale:* the stakeholder asks to edit the requirements and to navigate between them with a graph. The graph shows the neighbours of an artifact, and a reader meets others by name in what they read.
