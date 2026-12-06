---
version: 1
status: draft
title: Statements formalising nothing
relationships:
  deriveReqt:
  - HLR-FORMAL.TRACE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user requests the checks of a project's specification, reqman shall report each property, and each theorem that no other theorem uses, that formalises no artifact.

*Rationale:* a theorem that other theorems use is a step of their proofs; there are thousands in a large proof. One that no other uses is a result, and should state what an artifact states.
