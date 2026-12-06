---
title: Structural and Functional Design
---

This chapter specifies the designs that realise the decisions of the Detailed Refinement. Structural designs (SDS) give the shape of what is built: crates and modules, files and tables, interfaces and deployments. Functional designs (FDS) give its behaviour: the steps of each flow, what each step reads and writes, and what happens when a step fails. A design specifies rather than decides; where a choice among alternatives remains, it belongs to a decision.

Each design satisfies the decisions it realises and the base requirements it meets. A design that builds on another traces to it, so that a change to the other reaches it. Implementations (IMP), the markers in reqman's source code, are to satisfy the designs, and test cases (TC) to verify that they hold. A design's statements are written to be checked: an invariant of a structure is what an inspection or a test confirms, and a step of a flow is what a test observes. The names of crates, files, tables and commands belong to the designs and may change with them.

Where part of a design serves the bootstrap release in a way of its own, the design says so. A part that serves only requirements that the bootstrap release does not meet comes with the release that meets them ([Scope and Releases](introduction.scope-and-releases.md)). The designs are drafts, as the decisions are.

[Structure of reqman](structural-and-functional-design.structure-of-reqman.md)

[Files, Store and History](structural-and-functional-design.files-store-and-history.md)

[Change Sets and Impact](structural-and-functional-design.change-sets-and-impact.md)

[Checks and Editing](structural-and-functional-design.checks-and-editing.md)

[Views and Documents](structural-and-functional-design.views-and-documents.md)

[Source Code](structural-and-functional-design.source-code.md)

[Tests and Formal Checks](structural-and-functional-design.tests-and-formal-checks.md)

[Modules](structural-and-functional-design.modules.md)

[Agents](structural-and-functional-design.agents.md)

[Import and Exchange](structural-and-functional-design.import-and-exchange.md)

[Accounts and Access](structural-and-functional-design.accounts-and-access.md)
