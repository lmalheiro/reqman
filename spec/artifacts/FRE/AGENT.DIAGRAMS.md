---
version: 1
status: draft
title: Diagrams as their text
relationships:
  deriveReqt:
  - HLR-AGENT.CONTEXT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman returns an artifact to an agent, reqman shall return each diagram in the artifact's body as the text that the diagram is written in ([FRE-EDIT.DIAGRAM-01](EDIT.DIAGRAM.md)).
