---
version: 1
status: draft
title: Sample in a new specification
relationships:
  trace:
  - HLR-EDIT.NEWSPEC-02
coverage:
  refine:
  - UC
  deriveReqt:
  - FRE
---

WHEN reqman starts a specification, reqman shall fill each narrative section of that specification with an example of what the section holds.

Together, the examples make a small sample specification, which holds one example of each of these:

- an artifact of each type that the specification declares, related to the others as its refinement relates them;
- a class diagram in a structural design, and a sequence diagram in a functional design;
- the diagram of a domain, which shows its artifacts and the relationships between them;
- a local diagram of the artifacts around one of them;
- a description of the program as built, in UML.

Its introduction holds, besides, two sections on which the artifacts rely: The Refinement Model, which describes the types that the specification declares, what each stands for, and which relationship leads from one to another; and Conventions, which sets out how its requirements are worded, in the patterns of EARS. The author of a specification that reqman starts ([HLR-EDIT.NEWSPEC-02](EDIT.NEWSPEC.md)) reads the sample, and replaces it with their own artifacts and text.

*Rationale:* the stakeholder's request of 25 December 2026. Started empty, a specification shows its author the frame alone: how to write a use case, a decision or a design, which relationship leads where, and how to draw, they learn from another specification, or not at all.
