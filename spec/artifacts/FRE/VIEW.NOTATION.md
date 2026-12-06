---
version: 1
status: draft
title: Nodes and edges of the graph
relationships:
  deriveReqt:
  - HLR-VIEW.GRAPH-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall draw on the graph each artifact with its identifier, title and type, each relationship as an arrow from its source to its target labelled with its kind, and each conflict as a line between its two artifacts.

*Rationale:* a conflict binds its two artifacts alike ([FRE-MODEL.MUTUAL-01](MODEL.MUTUAL.md)), so its line has no direction.
