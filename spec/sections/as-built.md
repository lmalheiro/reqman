---
title: As Built
---

The chapters before this one say what reqman shall do, and how it is designed to do it. This one describes the program that there is: version 0.1.0 of the Rust workspace in `crates/`, drawn in UML. Its packages come first, then the machines that they run on, and then, part by part, the classes, the states that the main ones pass through, and the sequences in which they work together. The chapter holds no artifacts and settles nothing. The markers in the code say which designs the program meets, and [the Traceability Analysis](traceability-analysis.md) lists the obligations that no code meets yet. Where the program does something in another way than its design, [the last section](as-built.departures-from-the-design.md) says so.

A description that is kept by hand falls behind its program sooner or later. Therefore a test of the workspace compares this chapter with the code. It fails where a diagram shows a class, a member, an arrow between two classes or a dependency between two packages that the code does not have, where a class that is drawn whole has gained a member, and where a sequence calls a function that is not there. It cannot tell that a new class deserves a diagram, or that a sequence now takes its steps in another order. Once reqman draws its views of source code ([ADR-CODE.VIEWS-02](../artifacts/ADR/CODE.VIEWS.md)), such diagrams can come from the code itself.

[Reading the Diagrams](as-built.reading-the-diagrams.md)

[Packages](as-built.packages.md)

[Where It Runs](as-built.where-it-runs.md)

[The Core Library](as-built.the-core-library.md)

[Reading and Writing the Sources](as-built.reading-and-writing-the-sources.md)

[The Editor's Program](as-built.the-editor-s-program.md)

[What the Page and the Program Exchange](as-built.what-the-page-and-the-program-exchange.md)

[The Page](as-built.the-page.md)

[The Commands and the Agents' Server](as-built.the-commands-and-the-agents-server.md)

[Departures from the Design](as-built.departures-from-the-design.md)
