---
version: 1
status: draft
title: Transitions declared by markers
relationships:
  deriveReqt:
  - HLR-CODE.STATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall take as a transition of a state machine each marker in the source code that names the state before the transition, the state after it, and the function that makes it.

*Rationale:* such markers are comments, like the implementation markers ([FRE-CODE.MARKERS-01](CODE.MARKERS.md)); they work in every language, at the cost of being kept up to date by hand.
