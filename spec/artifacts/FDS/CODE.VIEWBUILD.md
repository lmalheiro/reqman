---
version: 1
status: draft
title: Building a source-code view
relationships:
  satisfy:
  - ADR-CODE.VIEWS-01
  trace:
  - SDS-CODE.VIEWKINDS-01
  - FDS-VIEW.DRAW-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A source-code view is built from the model of code and the citation index, then laid out and drawn as a graph view is ([ADR-CODE.VIEWS-01](../ADR/CODE.VIEWS.md)).

**Steps:**

1. Read the model of code at the revision, from the cache or from a reader: reqman's own for Rust, an extension for another language.
2. Select the view's elements: the packages, the modules of an opened package, the types of a module, the calls of a function to the depth that the user asks, the transitions of a state machine, or the nodes of a deployment.
3. Gather, for each package and module shown, the citations of the index that lie in its files, and list the artifacts they cite, each with its relationship, implementation or verification.
4. Lay out the view: with the layered layout for the package, class, state machine and deployment views; for a sequence view, with the lifelines in the order of their first call, and the messages in the order of the calls.
5. Draw it on the scene, naming beside the view the omissions of the model ([FRE-CODE.PARTIAL-01](../FRE/CODE.PARTIAL.md)).
