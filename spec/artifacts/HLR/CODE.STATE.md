---
version: 1
status: draft
title: UML state machine diagrams
coverage:
  refine:
  - UC-CODE.EXPLORE-01: Show the user selecting a state type and reading the state machine that the code makes.
  deriveReqt:
  - FRE-CODE.TRANSMARK-01: "Settle the first way a transition is recognised: from markers in the code, like those of HLR-CODE.TRACE-01, that name the state before, the state after and the function that makes the change."
  - FRE-CODE.TRANSFOUND-01: "Settle the second way: transitions that a language extension finds in the code itself, where it can, shown apart from those that markers declare."
---

WHEN a human user selects a type of the governed system's source code whose values are the states of a state machine, reqman shall display those states, with the transitions between them that the source code makes, as a UML state machine diagram.

How reqman recognises a transition, from the code alone or from markers the code carries like those of [HLR-CODE.TRACE-01](CODE.TRACE.md), is for the derived requirements to settle.
