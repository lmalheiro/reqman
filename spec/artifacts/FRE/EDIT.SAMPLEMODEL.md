---
version: 1
status: draft
title: Refinement model and conventions
relationships:
  deriveReqt:
  - HLR-EDIT.SAMPLE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman starts a specification, reqman shall write in its introduction a section The Refinement Model and a section Conventions.

The Refinement Model describes each type that the specification declares, what its artifacts stand for, and which relationships lead from one type to another, with the roles that each kind of relationship joins. Conventions sets out how the requirements are worded, in the patterns of EARS, each with an example about the program of the sample; how an identifier is formed, and when its version goes up; and how a marker in code is written. The author changes both where the project's own model and conventions differ.

*Rationale:* the artifacts rely on the two. What a type stands for, and the form of a requirement, are what an author needs before their first artifact.
