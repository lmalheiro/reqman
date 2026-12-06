---
version: 2
status: draft
title: reqman's test suites
relationships:
  satisfy:
  - ADR-TEST.TOOLS-01
  - REQ-TEST.OPCOVER-01
  - REQ-TEST.GUIOS-01
  - REQ-TEST.SCENARIOS-01
  trace:
  - SDS-ARCH.API-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman's automated tests are four suites of Rust tests in its workspace, which continuous integration runs on each change ([ADR-TEST.TOOLS-01](../ADR/TEST.TOOLS.md)).

**Elements:**

- `tests/api`: tests, run by cargo-nextest, that start a service with an empty store and call it through the client that `reqman-api` generates. The client records, in a file per test process, the identifier of each operation it calls. A step after the suite compares the operations recorded with those that the OpenAPI document lists, and fails the change's check, naming each operation that no test called ([REQ-TEST.OPCOVER-01](../REQ/TEST.OPCOVER.md)). The suite runs against SQLite and, from the release that runs the service in a cloud, against PostgreSQL.
- `tests/surfaces`: tests of the MCP server and of the reqman program's commands, which check that each tool and command reaches the operation it names.
- `tests/clients`: tests that drive the clients through WebDriver with the thirtyfour library: the desktop client through tauri-driver on Linux and Windows, and through Appium's Mac2 driver on macOS; the web client through each browser's own driver. They run on each system of [REQ-ARCH.OSLIST-01](../REQ/ARCH.OSLIST.md), on Debian 13 alone for the bootstrap release, and, from the release that delivers the web client, in each browser of [REQ-ARCH.BROWSERS-01](../REQ/ARCH.BROWSERS.md) ([REQ-TEST.GUIOS-01](../REQ/TEST.GUIOS.md)).
- `tests/features`: Gherkin scenarios, run by the cucumber crate, one feature per use case and one scenario per flow, whose steps drive reqman through its HTTP API. Each scenario carries a tag that is the identifier of the test case it carries out, and the runner fails a scenario whose tags name no test case of reqman's specification ([REQ-TEST.SCENARIOS-01](../REQ/TEST.SCENARIOS.md)).

**Invariants:** from the release that keeps test runs, the suites submit their results to reqman as runs ([FDS-TEST.INGEST-01](../FDS/TEST.INGEST.md)), so that reqman's own specification shows the results of its test cases.
