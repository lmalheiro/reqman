---
version: 1
status: draft
title: Graphs drawn on a WebGL canvas
relationships:
  satisfy:
  - FRE-VIEW.NOTATION-01
  - FRE-VIEW.FILTER-01
  - FRE-VIEW.ONETYPE-01
  - FRE-VIEW.DETAIL-01
  - FRE-VIEW.MATCHES-01
  - FRE-VIEW.DIRECTION-01
  - FRE-VIEW.DRILLDOWN-01
  - FRE-VIEW.CROSSLINKS-01
  - FRE-VIEW.NOCOLOUR-01
  - FRE-VIEW.MARKFILTER-02
  - FRE-VIEW.CHANGEMARKS-01
  - FRE-TEST.MARK-01
  trace:
  - ADR-ARCH.CLIENTS-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** the front end ([ADR-ARCH.CLIENTS-01](ARCH.CLIENTS.md)) draws the graph views on a canvas through WebGL2, at positions that a layered layout computes.

- The layout is written in Rust, and places artifacts in layers along the direction of derivation. It runs in a web worker for the graph in view, or, for a large graph, as a job of the service, which keeps the layout of each state of a specification for the clients that ask for it again.
- Each artifact is a card with its identifier, title and type; each relationship an arrow from its source to its target, labelled with its kind; each conflict a line without arrow-heads between its two artifacts ([FRE-VIEW.NOTATION-01](../FRE/VIEW.NOTATION.md)). Zoomed out, cards give way to shapes with labels, and then to dots.
- Each mark, such as a status, suspect, an open conflict, an unmet obligation or a test case's latest result ([FRE-TEST.MARK-01](../FRE/TEST.MARK.md)), is drawn with a shape and a word as well as a colour ([FRE-VIEW.NOCOLOUR-01](../FRE/VIEW.NOCOLOUR.md)).
- Filters hide and show the artifacts of chosen types and the relationships of chosen kinds ([FRE-VIEW.FILTER-01](../FRE/VIEW.FILTER.md)), and keep only the artifacts that carry a chosen mark ([FRE-VIEW.MARKFILTER-02](../FRE/VIEW.MARKFILTER.md)). A focus keeps the chain up from an artifact, down from it, or both ([FRE-VIEW.DIRECTION-01](../FRE/VIEW.DIRECTION.md)). A search brings its matches into view one after the other ([FRE-VIEW.MATCHES-01](../FRE/VIEW.MATCHES.md)).
- Selecting an artifact displays its content beside the graph ([FRE-VIEW.DETAIL-01](../FRE/VIEW.DETAIL.md)). On the graph of domains, selecting a domain opens the graph of its artifacts ([FRE-VIEW.DRILLDOWN-01](../FRE/VIEW.DRILLDOWN.md)), and selecting the link between two domains lists the relationships it counts ([FRE-VIEW.CROSSLINKS-01](../FRE/VIEW.CROSSLINKS.md)).
- Beside the canvas, the view keeps a description of what it draws, for the platform's accessibility interface.

**Context:** the graph views of [HLR-VIEW.GRAPH-01](../HLR/VIEW.GRAPH.md), [HLR-VIEW.SEARCH-01](../HLR/VIEW.SEARCH.md), [HLR-VIEW.FOCUS-01](../HLR/VIEW.FOCUS.md), [HLR-VIEW.DOMAIN-01](../HLR/VIEW.DOMAIN.md) and [HLR-VIEW.STATUS-02](../HLR/VIEW.STATUS.md). [The appendix on client technology](../../sections/one-code-base-for-both-clients.md) names what decides for them: the size of graph that stays fluid, a layout that a browser can run, and long work kept off the view's thread.

**Alternatives:**

- SVG elements: the browser gives hit-testing, text and accessibility, but slows down as the elements run into the thousands.
- The layout of Graphviz, compiled to WebAssembly: the predecessor's layouts, but a C library in the client, and a small change can move the whole graph.
- A force-directed layout: good at showing clusters, but it hides the direction of derivation, which readers follow.

**Consequences:** [REQ-VIEW.FLUID-01](../REQ/VIEW.FLUID.md) sets the size of graph that must stay fluid, which the prototype of [ADR-ARCH.CLIENTS-01](ARCH.CLIENTS.md) measures. The layout and the drawing also serve the diagrams of documents ([ADR-VIEW.PUBLISH-03](VIEW.PUBLISH.md)) and the source-code views ([ADR-CODE.VIEWS-02](CODE.VIEWS.md)).
