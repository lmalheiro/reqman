---
version: 1
status: draft
title: Derivation cycles shown
relationships:
  deriveReqt:
  - HLR-CHECK.STRUCTURE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman reports a cycle of deriveReqt and refine relationships, reqman shall give the artifacts and the relationships along the cycle, in their order.

*Rationale:* a cycle can pass through many artifacts; shown in order, it lets the author choose the relationship to remove.
