---
version: 1
status: draft
title: Neighbourhood focus
coverage:
  refine:
  - UC-VIEW.EXPLORE-01: Show the user focusing the graph on an artifact to see its neighbourhood, and widening or narrowing the depth.
  deriveReqt:
  - FRE-VIEW.DIRECTION-01: "Let the user choose the direction of a focus: toward what the artifact derives from, toward its dependents, or both, as the reqman-context skill does."
---

WHEN a human user focuses the graph on an artifact, reqman shall restrict the graph to that artifact and the artifacts related to it, up to the depth the user chooses.
