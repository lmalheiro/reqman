---
version: 1
status: draft
title: Laying out and drawing a graph
relationships:
  satisfy:
  - ADR-VIEW.GRAPH-01
  trace:
  - SDS-VIEW.SCENE-01
  - FDS-ARCH.JOBQUEUE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The layout, in `reqman-layout`, places a graph in layers along the direction of derivation, and the front end draws it on the scene of [SDS-VIEW.SCENE-01](../SDS/VIEW.SCENE.md) ([ADR-VIEW.GRAPH-01](../ADR/VIEW.GRAPH.md)).

**Steps:**

1. Select: apply the view's filters of types, kinds and marks ([FRE-VIEW.FILTER-01](../FRE/VIEW.FILTER.md), [FRE-VIEW.MARKFILTER-02](../FRE/VIEW.MARKFILTER.md)) and its focus, up from an artifact, down from it, or both ([FRE-VIEW.DIRECTION-01](../FRE/VIEW.DIRECTION.md)). On the graph of domains, gather the artifacts of each domain into one node, and the relationships between two domains into one edge that counts them.
2. Lay out: reverse the edges that close cycles; give each node the layer of the longest path from it to a node that targets none, so that the most abstract artifacts lie on the first layer; add a point on each layer that an edge crosses; order the nodes of each layer by the mean position of their neighbours, sweeping down and up a fixed number of times from the previous layout's order; then assign coordinates that straighten the edges.
3. Place the work: in a web worker of the client when the selected graph has no more nodes than a threshold that the client sets, and otherwise in a job of the service, which keeps each layout by project, position of the log and selection, for the clients that ask for it again.
4. Draw: write the scene's buffers and its accessibility description, with cards, arrows and conflict lines as [FRE-VIEW.NOTATION-01](../FRE/VIEW.NOTATION.md) sets.
5. Interact: zooming and panning change the transform; selecting a node shows its content beside the graph ([FRE-VIEW.DETAIL-01](../FRE/VIEW.DETAIL.md)); selecting a domain opens the graph of its artifacts ([FRE-VIEW.DRILLDOWN-01](../FRE/VIEW.DRILLDOWN.md)); selecting the edge between two domains lists the relationships it counts ([FRE-VIEW.CROSSLINKS-01](../FRE/VIEW.CROSSLINKS.md)); and a search lists its matches and brings each into view in turn ([FRE-VIEW.MATCHES-01](../FRE/VIEW.MATCHES.md)).

**Invariants:** the same graph and selection, laid out from the same previous order, give the same layout, in the worker and in the service.
