---
version: 1
status: draft
title: Diagrams in the sample
relationships:
  deriveReqt:
  - HLR-EDIT.SAMPLE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman starts a specification, reqman shall write in its sample a diagram of each of these kinds: a class diagram in a structural design, a sequence diagram in a functional design, the diagram of the sample's domain, a local diagram of one of its artifacts, and a description of the program as built, in UML.

Each draws in the clients, and in the document that the specification's files build ([FRE-EDIT.NEWFILES-02](EDIT.NEWFILES.md)). The sequence diagram holds an asynchronous call among its interactions.

*Rationale:* a diagram takes the macros of several packages ([FRE-EDIT.DIAGRAM-01](EDIT.DIAGRAM.md)). One that draws from the start shows its author the way to their own.
