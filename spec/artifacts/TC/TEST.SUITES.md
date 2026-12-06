---
version: 2
status: draft
title: reqman's own test suites
relationships:
  verify:
  - SDS-TEST.SUITES-02
  - REQ-TEST.OPCOVER-01
  - REQ-TEST.SCENARIOS-01
  - REQ-TEST.GUIOS-01
coverage:
  satisfy:
  - IMP
---

**Method:** inspection of continuous integration, with scripted steps.

**Steps:**

1. On a branch, add an operation to the API that no test calls. Expect the change's check failed, naming the operation ([REQ-TEST.OPCOVER-01](../REQ/TEST.OPCOVER.md)).
2. Add a scenario without a tag, and one whose tag names no test case of reqman's specification. Expect the runner to fail each ([REQ-TEST.SCENARIOS-01](../REQ/TEST.SCENARIOS.md)).
3. List the features and their scenarios. Expect one feature per use case, one scenario per flow that the release carries out, and each scenario tagged with the identifier of a test case ([SDS-TEST.SUITES-02](../SDS/TEST.SUITES.md), [REQ-TEST.SCENARIOS-01](../REQ/TEST.SCENARIOS.md)).
4. Read the configuration and the log of a run of continuous integration. Expect the client tests run on each system of [REQ-ARCH.OSLIST-01](../REQ/ARCH.OSLIST.md), on Debian 13 alone for the bootstrap release, and, from the release that delivers the web client, in each browser of [REQ-ARCH.BROWSERS-01](../REQ/ARCH.BROWSERS.md) ([REQ-TEST.GUIOS-01](../REQ/TEST.GUIOS.md)); and the API tests run with SQLite and, from the release that runs the service in a cloud, with PostgreSQL ([SDS-TEST.SUITES-02](../SDS/TEST.SUITES.md)).
5. Expect a test of `tests/surfaces` for each tool of the MCP server and each command of the program, checking the operation it reaches; and, from the release that keeps test runs, each suite's results submitted to reqman as a run ([SDS-TEST.SUITES-02](../SDS/TEST.SUITES.md)).
