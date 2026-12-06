---
version: 1
status: draft
title: Project-defined artifact types
coverage:
  deriveReqt:
  - FRE-MODEL.TYPEROLE-01: "Give each type the role its artifacts play in the Refinement Model (requirement, use case, decision, design, test case or implementation), which the relationship rules check. A stereotype cannot tell the roles apart: a functional requirement and a functional design share one."
  - FRE-MODEL.UNDECLARED-01: Report every artifact whose prefix names no declared type, as the predecessor's tracing report does, since edits made outside reqman can bring one in.
  - FRE-MODEL.TYPEINUSE-02: "Protect the types in use: a change that removes a type, or changes its prefix, while artifacts of that type exist is refused."
---

reqman shall let a user declare, for each project, the artifact types its specification uses, each with an identifier prefix, a stereotype, a description, and whether the type is terminal.

*Rationale:* projects need different levels of refinement; the types of this document are one choice among many.
