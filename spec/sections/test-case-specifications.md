---
title: Test Case Specifications
---

This chapter specifies the test cases that verify reqman. A test case (TC) says how it is carried out, from what starting point, and what each of its steps must yield. It verifies each artifact that it names, and each of its steps names, in parentheses, the artifact whose statement the step checks; a step of a test case that verifies a use case checks a flow of that use case. A test case passes when each of its steps yields the result that it expects, and fails otherwise. The tests that carry out a test case cite it, so that reqman's specification links each test case to its tests and, from the release that keeps test runs, to their results ([SDS-TEST.SUITES-02](../artifacts/SDS/TEST.SUITES.md)).

**Methods.** A test case's method says where it runs. The first four are the suites of [SDS-TEST.SUITES-02](../artifacts/SDS/TEST.SUITES.md), which continuous integration runs on each change to reqman's repository.

- **Acceptance:** a feature of `tests/features`. A test case that verifies a use case is carried out by one scenario per flow of the use case, its main flow and each alternative flow, and each scenario carries the test case's identifier as a tag. The scenarios drive reqman through its HTTP API, and check what a client would show through the data that the API returns.
- **API:** tests of `tests/api`, which start a service with an empty store and call it through the generated client, once with PostgreSQL and once with SQLite.
- **Surfaces:** tests of `tests/surfaces`, which call the tools of the MCP server and the commands of the `reqman` program.
- **Client:** tests of `tests/clients`, which drive a client's graphical interface through WebDriver, on each system and in each browser of [REQ-TEST.GUIOS-01](../artifacts/REQ/TEST.GUIOS.md).
- **Crate:** the tests of one crate, which call its functions without a service. Those of the core library run on each target for which the library is built.
- **Measurement:** a timed run on a machine that the test case names, repeated ten times. Each of the ten runs must meet the bound.
- **Inspection:** a reading of the code, the build or a deployment against what the test case lists, by a developer other than the author of the change. Continuous integration runs each step that a script can carry out.

**Starting point.** Unless its setup says otherwise, a test case starts from the *sample project*: a project of the tests' fixtures whose types are those of this specification, and which holds artifacts of each type, linked by each kind of relationship, in nested sections. Users with each role of [FRE-TENANT.ROLES-01](../artifacts/FRE/TENANT.ROLES.md) work on it, and an agent acts for its author. A step that accepts a change set accepts it through the service; in the bootstrap release, where the repository holds the specification, the step merges a commit to the main line instead ([FDS-INTEROP.MAINLINE-02](../artifacts/FDS/INTEROP.MAINLINE.md)).

**Releases.** A test case enters the suites with the release that delivers what it verifies: the test cases of artifacts that the bootstrap release does not meet run from the release that meets them, and the scenario of a use case flow from the release that can carry the flow out ([HLR-TEST.ACCEPT-01](../artifacts/HLR/TEST.ACCEPT.md)). Likewise, a step that needs what only a later release delivers, such as a role, a finding, a thread, a candidate conflict, a parameter, an approval, a release or a dependency on another project's release, runs from that release, and so does the part of a method that needs PostgreSQL or the web client. A measurement whose bound the stakeholder has not yet given reports the times it measures, and passes or fails once the bound is given.

The sections follow the domains of the High-Level Requirements chapter. Each opens with the test cases of its domain's use cases, followed by those of its functional and base requirements and of the designs that realise them.

[Goal, Scope and Releases](test-case-specifications.goal-scope-and-releases.md)

[Specification Model](test-case-specifications.specification-model.md)

[Authoring](test-case-specifications.authoring.md)

[Consistency Checks](test-case-specifications.consistency-checks.md)

[Impact Analysis and Change Propagation](test-case-specifications.impact-analysis-and-change-propagation.md)

[Conflict Analysis](test-case-specifications.conflict-analysis.md)

[Visualisation and Publishing](test-case-specifications.visualisation-and-publishing.md)

[Source Code](test-case-specifications.source-code.md)

[Tests and Test Results](test-case-specifications.tests-and-test-results.md)

[Formal Models and Proofs](test-case-specifications.formal-models-and-proofs.md)

[Modular Specifications](test-case-specifications.modular-specifications.md)

[AI Agents](test-case-specifications.ai-agents.md)

[Collaboration](test-case-specifications.collaboration.md)

[Interoperability](test-case-specifications.interoperability.md)

[Architecture and Deployment](test-case-specifications.architecture-and-deployment.md)

[Accounts, Groups, Roles and Users](test-case-specifications.accounts-groups-roles-and-users.md)
