---
version: 1
status: draft
title: Responses within a size
relationships:
  deriveReqt:
  - HLR-AGENT.CONTEXT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN an agent bounds the size of a response, reqman shall return no more than that size, with the rest available in further responses.

*Rationale:* an agent works within a context window of limited size; an answer that overflows it is lost.
