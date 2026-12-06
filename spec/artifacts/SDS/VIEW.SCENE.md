---
version: 1
status: draft
title: Scene of a graph view
relationships:
  satisfy:
  - ADR-VIEW.GRAPH-01
  - REQ-VIEW.FLUID-01
  trace:
  - SDS-ARCH.CLIENT-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A graph view draws a scene on a canvas through WebGL2 ([ADR-VIEW.GRAPH-01](../ADR/VIEW.GRAPH.md)). The scene holds the following.

**Elements:**

- The layout: each node's layer, position and size, and each edge's route, as a curve through the points that the layout gives ([FDS-VIEW.DRAW-01](../FDS/VIEW.DRAW.md)).
- Buffers in the graphics processor's memory, written when the layout or the marks change: one instance per node, with its position, its shape and its marks; the edges as curves, with their arrow-heads and labels; and the text of cards and labels as glyphs of a font atlas of signed distances, which stays sharp at every zoom.
- Three levels of detail, chosen by the zoom: cards with identifier, title and type; shapes with the identifier alone; and dots.
- The marks, each drawn as a shape, a word and a colour, so that none rests on colour alone ([FRE-VIEW.NOCOLOUR-01](../FRE/VIEW.NOCOLOUR.md)).
- A grid index of nodes and edges, which finds what lies under the pointer and what lies in view.
- The accessibility description: a hidden list, in the page, of the artifacts in view, each with its marks and its relationships, which the platform's accessibility interface reads, and the client tests too ([SDS-TEST.SUITES-02](TEST.SUITES.md)).

**Invariants:** zooming and panning change only the view's transform. Each frame draws the buffers already written, culled to the cells of the grid in view, at the level of detail of the zoom; no frame lays out, writes buffers or allocates memory. A frame's work is thus bounded by the nodes in view, which the prototype of [ADR-ARCH.CLIENTS-01](../ADR/ARCH.CLIENTS.md) measures against the *G* artifacts and *F* frames per second of [REQ-VIEW.FLUID-01](../REQ/VIEW.FLUID.md). The source-code views draw on the same scene, with the shapes of UML ([SDS-CODE.VIEWKINDS-01](CODE.VIEWKINDS.md)).
