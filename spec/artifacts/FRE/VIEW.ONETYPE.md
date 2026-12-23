---
version: 1
status: draft
title: One type shown alone
relationships:
  deriveReqt:
  - HLR-VIEW.GRAPH-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user asks to see the artifacts of one type alone, reqman shall show on the graph the artifacts of that type and of no other type.

*Rationale:* hiding the other types one by one takes a step for each of them, while a reader often wants a single type by itself, such as the test cases of a domain.
