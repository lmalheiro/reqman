---
title: High-Level Refinement
---

The high-level requirements say what reqman must do. This chapter elaborates them in two ways. Use cases (UC) show reqman in use: each follows its actors towards one goal, step by step, and refines the high-level requirements that its scenario elaborates. A use case adds no obligation: what it shows reqman doing, the requirements it refines bind, with those derived from them. Functional requirements (FRE) derive from the high-level requirements and add the detail that a test can check, still without choosing a design. In particular, they settle the questions that the high-level requirements leave to their derived requirements. Each high-level requirement names the use cases and functional requirements it expects, with a note of what each must specify, and the artifacts below answer those notes.

A test case that walks a use case's main flow is to verify it. An architecture decision of the Detailed Refinement chapter is to satisfy each functional requirement, and a test case is to verify it.

The base requirements (REQ) that some high-level requirements expect follow the architecture decisions, in the Detailed Refinement chapter. Most of them constrain the design rather than a function: the tiers, clients, platforms, deployment and scaling of the ARCH domain, which the architecture decisions shape. The performance requirements among them need figures that the stakeholder has yet to give ([Open Questions](introduction.open-questions.md)).

[Use Cases](high-level-refinement.use-cases.md)

[Goal, Scope and Releases](high-level-refinement.goal-scope-and-releases.md)

[Specification Model](high-level-refinement.specification-model.md)

[Authoring](high-level-refinement.authoring.md)

[Consistency Checks](high-level-refinement.consistency-checks.md)

[Impact Analysis and Change Propagation](high-level-refinement.impact-analysis-and-change-propagation.md)

[Conflict Analysis](high-level-refinement.conflict-analysis.md)

[Visualisation and Publishing](high-level-refinement.visualisation-and-publishing.md)

[Source Code](high-level-refinement.source-code.md)

[Tests and Test Results](high-level-refinement.tests-and-test-results.md)

[Formal Models and Proofs](high-level-refinement.formal-models-and-proofs.md)

[Modular Specifications](high-level-refinement.modular-specifications.md)

[AI Agents](high-level-refinement.ai-agents.md)

[Collaboration](high-level-refinement.collaboration.md)

[Interoperability](high-level-refinement.interoperability.md)

[Accounts, Groups, Roles and Users](high-level-refinement.accounts-groups-roles-and-users.md)
