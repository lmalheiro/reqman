---
version: 1
status: draft
title: Graph size kept fluid
relationships:
  deriveReqt:
  - HLR-VIEW.GRAPH-01
  - ADR-VIEW.GRAPH-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

WHILE a human user zooms or pans a graph of up to *G* artifacts with their relationships, reqman shall redraw the graph at least *F* times per second.

*G* and *F*, and the workstation on which they are measured, are for the stakeholder to give.

*Rationale:* [HLR-VIEW.GRAPH-01](../HLR/VIEW.GRAPH.md) leaves the size of graph that must stay responsive to a derived requirement. The canvas of [ADR-VIEW.GRAPH-01](../ADR/VIEW.GRAPH.md) is chosen to meet it, and the prototype of [ADR-ARCH.CLIENTS-01](../ADR/ARCH.CLIENTS.md) is to show that it does.
