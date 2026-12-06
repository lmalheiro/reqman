---
version: 1
status: draft
title: Role of each artifact type
relationships:
  deriveReqt:
  - HLR-MODEL.TYPES-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall let a user give each artifact type of a project one of the roles requirement, use case, decision, design, test case and implementation.

*Rationale:* the relationship rules restrict the roles of the source and the target of each relationship kind ([the table of relationship kinds](../../sections/introduction.the-refinement-model.md)), so reqman must know the role of each artifact. Its stereotype cannot tell: in this document, a functional requirement (FRE) and a functional design (FDS) share one.
