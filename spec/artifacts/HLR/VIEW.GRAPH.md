---
version: 1
status: draft
title: Zoomable relationship graph
coverage:
  refine:
  - UC-VIEW.EXPLORE-01: "Show a human user finding their way around a specification on its graph: zooming, panning, filtering and opening artifacts."
  deriveReqt:
  - FRE-VIEW.NOTATION-01: Specify what the graph shows of each artifact (identifier, title, type) and of each relationship (kind, direction).
  - FRE-VIEW.FILTER-01: Let a human user hide and show the artifacts of chosen types and the relationships of chosen kinds.
  - FRE-VIEW.ONETYPE-01: Let a human user see the artifacts of one type alone, without hiding the other types one by one.
  - FRE-VIEW.DETAIL-01: Show the full content of an artifact that the user selects on the graph, without leaving the graph.
  - REQ
---

reqman shall display a project's artifacts and their relationships as a graph that a human user can zoom and pan.

The size of graph that must stay responsive is left to a derived performance requirement.
