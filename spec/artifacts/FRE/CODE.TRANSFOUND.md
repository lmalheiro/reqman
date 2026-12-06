---
version: 1
status: draft
title: Transitions found in the code
relationships:
  deriveReqt:
  - HLR-CODE.STATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHERE a language extension finds the transitions of a state machine in the code itself, reqman shall display them, marked apart from those that markers declare.

*Rationale:* a transition found in the code may be incomplete or wrong where the code is too dynamic to follow; the reader should know which transitions a person declared.
