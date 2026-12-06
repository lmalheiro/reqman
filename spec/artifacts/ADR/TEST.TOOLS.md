---
version: 1
status: draft
title: Rust API tests, WebDriver, Cucumber
relationships:
  satisfy:
  - HLR-TEST.API-01
  - HLR-TEST.GUI-01
  - HLR-TEST.ACCEPT-01
  trace:
  - ADR-ARCH.CLIENTS-01
  - ADR-AGENT.PROTOCOL-01
coverage:
  satisfy:
  - SDS
---

**Decision:** reqman's own automated tests are built as follows.

- The interface tests are Rust tests, run by cargo-nextest, that call the service through a client generated from its OpenAPI document; the MCP server and the command-line program have tests of their own for their mapping onto the API. Each request that the tests make records its operation. After the tests, continuous integration compares the operations recorded with those that the OpenAPI document describes, and fails if one has no test ([REQ-TEST.OPCOVER-01](../REQ/TEST.OPCOVER.md)).
- The client tests are Rust tests that drive each client through WebDriver, with the thirtyfour library: the desktop client through tauri-driver on Linux and Windows, and on macOS, where its web view has no WebDriver, through Appium's Mac2 driver, which works through the accessibility interface; the web client through each browser's own driver. They read what a client displays from its page and, for a graph drawn on a canvas, from the description that the view keeps for accessibility ([ADR-VIEW.GRAPH-01](VIEW.GRAPH.md)). They run on each platform that the client supports ([REQ-TEST.GUIOS-01](../REQ/TEST.GUIOS.md)).
- The acceptance tests are Cucumber scenarios, written in Gherkin and run in Rust by the cucumber crate: one scenario per use case flow, each tagged with the test case it carries out ([REQ-TEST.SCENARIOS-01](../REQ/TEST.SCENARIOS.md)). Their steps drive reqman through its HTTP API, which offers every operation that a client offers ([HLR-AGENT.ACCESS-01](../HLR/AGENT.ACCESS.md)); what only a client does is for the client tests.

**Context:** [HLR-TEST.API-01](../HLR/TEST.API.md), [HLR-TEST.GUI-01](../HLR/TEST.GUI.md) and [HLR-TEST.ACCEPT-01](../HLR/TEST.ACCEPT.md) ask for automated tests of the interfaces, the clients and the use cases, from the bootstrap release on; their notes ask for the tools, and for the interface through which the scenarios drive reqman.

**Alternatives:**

- Scenarios that drive the clients: closest to a person's use, but slow and fragile, and they would test display a second time.
- Playwright for the clients: strong tooling, but it cannot reach the desktop client's web views on Linux and macOS, and its tests are written in languages that [HLR-ARCH.RUST-01](../HLR/ARCH.RUST.md) does not allow.

**Consequences:** Gherkin is the language of behaviour-driven development that [HLR-ARCH.RUST-01](../HLR/ARCH.RUST.md) allows, and the steps behind it are Rust. The client tests stay small because they aim at display and interaction ([HLR-TEST.GUI-01](../HLR/TEST.GUI.md)). The tests on macOS need a macOS machine in continuous integration, from the release that supports macOS.
