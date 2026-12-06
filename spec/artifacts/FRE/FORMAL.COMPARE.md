---
version: 1
status: draft
title: Model and code side by side
relationships:
  deriveReqt:
  - HLR-FORMAL.DIAGRAM-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall let a human user display the state machine diagram of a formal model beside the one that reqman draws from a type of the source code ([HLR-CODE.STATE-01](../HLR/CODE.STATE.md)).

*Rationale:* side by side, a reader sees where the code's states and transitions depart from the design that the model checked.
