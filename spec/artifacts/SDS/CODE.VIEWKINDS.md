---
version: 1
status: draft
title: Source-code views in UML
relationships:
  satisfy:
  - ADR-CODE.VIEWS-02
  trace:
  - SDS-CODE.MODEL-01
  - SDS-VIEW.SCENE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The source-code views draw the model of code in the notation of UML, on the scene of the graph views ([ADR-CODE.VIEWS-02](../ADR/CODE.VIEWS.md), [SDS-VIEW.SCENE-01](VIEW.SCENE.md)).

**Elements:**

- The package view: packages as UML packages and dependencies as dashed arrows, with the packages from outside the project in a group of their own, which a user hides or shows ([FRE-CODE.EXTERNAL-01](../FRE/CODE.EXTERNAL.md)). Opening a package shows its modules and the dependencies between them ([FRE-CODE.PKGOPEN-01](../FRE/CODE.PKGOPEN.md)).
- The class view: classes and interfaces with compartments for fields and methods, which a user shows or hides, and realisations, generalisations and associations as UML draws them.
- The sequence view: one lifeline for each type or module whose functions the calls reach, the calls as messages in their order, and the frames as combined fragments, `alt` for a branch and `loop` for a loop.
- The state machine view: states as rounded boxes, and transitions as arrows labelled with their function, those found in the code drawn apart from those that markers declare.
- The deployment view: nodes as boxes, the programs they run as deployed artifacts inside them, and the communication paths as lines ([FRE-CODE.DEPLOYMAP-01](../FRE/CODE.DEPLOYMAP.md)).
- On each package and module, the artifacts that the elements inside it implement or verify, gathered from the citations in its files ([FRE-CODE.ROLLUP-01](../FRE/CODE.ROLLUP.md)).

**Invariants:** each view offers the zoom, panning, search, focus and marks of the graph views, and each element links to its file and lines at the revision read ([FRE-CODE.SOURCELINK-01](../FRE/CODE.SOURCELINK.md)).
