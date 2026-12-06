---
version: 1
status: draft
title: Expectations returned
relationships:
  deriveReqt:
  - HLR-AGENT.CONTEXT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN an agent requests an artifact by its identifier, reqman shall return the coverage obligations that name that identifier, with their notes, whether or not the specification holds the artifact yet.

*Rationale:* this is how the `reqman-context` skill briefs an agent that is to write a planned artifact: the notes say what the artifact must settle.
