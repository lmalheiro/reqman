---
version: 1
status: draft
title: An artifact of each type
relationships:
  deriveReqt:
  - HLR-EDIT.SAMPLE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman starts a specification, reqman shall write in it an artifact of each type that the specification declares, other than those of the implementation, related to one another as the specification's refinement model relates their types.

Together they make the sample of a small program, in one domain. Each is written as the model wants its type written: a use case with its flows, a decision with its context, its alternatives and its consequences, a design with its steps. Each declares the obligations of its type. An implementation is a marker in code, and a new specification holds no code: its introduction shows how a marker is written ([FRE-EDIT.SAMPLEMODEL-01](EDIT.SAMPLEMODEL.md)), and the obligations that markers meet stay open.

*Rationale:* an author learns a type from an artifact of it, and a relationship from two artifacts that it joins.
