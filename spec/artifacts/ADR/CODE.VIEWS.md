---
version: 1
status: draft
title: UML views drawn from a code model
relationships:
  satisfy:
  - FRE-CODE.PKGOPEN-01
  - FRE-CODE.EXTERNAL-01
  - FRE-CODE.ROLLUP-01
  - FRE-CODE.DEPLOYMAP-01
  trace:
  - ADR-CODE.PLUGINS-01
  - ADR-VIEW.GRAPH-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** reqman draws the source-code views itself, from the model of code ([ADR-CODE.PLUGINS-01](CODE.PLUGINS.md)), with the layout and the drawing of the graph views ([ADR-VIEW.GRAPH-01](VIEW.GRAPH.md)), in the notation of UML.

- The package view draws packages and the dependencies between them. Opening a package shows its modules and the dependencies between those ([FRE-CODE.PKGOPEN-01](../FRE/CODE.PKGOPEN.md)). Packages from outside the project are drawn apart, and a user hides or shows them ([FRE-CODE.EXTERNAL-01](../FRE/CODE.EXTERNAL.md)).
- Each package and each module shows the artifacts that the elements inside it implement or verify, gathered from the citation index ([ADR-CODE.CITATIONS-02](CODE.CITATIONS.md)) by the file and line of each citation ([FRE-CODE.ROLLUP-01](../FRE/CODE.ROLLUP.md)).
- The deployment view draws machines, containers and workloads as nodes, the programs they run as deployed artifacts, and the connections between them as communication paths ([FRE-CODE.DEPLOYMAP-01](../FRE/CODE.DEPLOYMAP.md)).

**Context:** [HLR-CODE.PACKAGES-01](../HLR/CODE.PACKAGES.md), [HLR-CODE.UML-01](../HLR/CODE.UML.md), [HLR-CODE.DEPLOYMENT-01](../HLR/CODE.DEPLOYMENT.md) and [HLR-CODE.OVERLAY-01](../HLR/CODE.OVERLAY.md).

**Alternatives:**

- PlantUML: a mature notation, but a Java program, a second layout, and static images that a user cannot open or filter.
- Mermaid, as in bodies: code hosts render it, but its layouts of large diagrams are poor, and it draws no UML deployment diagrams.

**Consequences:** the source-code views behave as the graph views do: zoom, pan, search, focus and marks.
