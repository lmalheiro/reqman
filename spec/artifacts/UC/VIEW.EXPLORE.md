---
version: 1
status: draft
title: Explore a specification
relationships:
  refine:
  - HLR-VIEW.GRAPH-01
  - HLR-VIEW.SEARCH-01
  - HLR-VIEW.FOCUS-01
  - HLR-VIEW.DOMAIN-01
coverage:
  verify:
  - TC
---

A human user new to a specification finds their way around it on its graphs.

**Actor:** a reader, a human user.

**Main flow:**

1. The reader opens the project's domain overview: each domain with its number of artifacts of each type, and the number of relationships between domains.
2. The reader selects the link between two domains, to list the relationships it counts, then opens one of the two domains. reqman shows the graph of its artifacts.
3. The reader zooms and pans, and hides the test cases and the trace relationships to thin the graph.
4. The reader searches the graph for a term. reqman brings the first artifact that matches into view, highlighted, and the reader steps through the others.
5. The reader focuses the graph on one artifact, down the chain to depth one, then widens the depth to two, then turns the focus up the chain.
6. The reader selects an artifact, and reads its full content beside the graph, with its status, its suspect and conflict marks, and the state of its obligations.

**Outcome:** the reader has found where a concern lives, and the artifacts around it.
