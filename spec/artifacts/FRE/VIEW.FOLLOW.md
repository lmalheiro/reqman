---
version: 1
status: draft
title: Graph follows the reader
relationships:
  deriveReqt:
  - HLR-VIEW.NAVIGATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a client displays an artifact that its graph does not show, reqman shall turn the graph to one of the same extent that shows the artifact.

The extent of a graph is the whole project, one domain, or what lies around one artifact up to a depth and in a direction ([FRE-VIEW.DIRECTION-01](VIEW.DIRECTION.md)). From the graph of domains, reqman turns to the graph of the artifact's domain.

*Rationale:* the graph stays the map of where the reader is, and the extent that they chose stays theirs.
