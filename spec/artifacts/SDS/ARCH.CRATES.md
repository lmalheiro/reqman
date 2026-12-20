---
version: 2
status: draft
title: Crates of reqman's workspace
relationships:
  satisfy:
  - ADR-MODEL.CORE-02
  - REQ-ARCH.STABLE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman's code is one Cargo workspace. Its crates, and the direction of the dependencies between them, keep the model and its rules free of input and output, so that every tier compiles the same code ([ADR-MODEL.CORE-02](../ADR/MODEL.CORE.md)).

**Elements:**

- `reqman-core`: the model, its rules and every computation over it ([SDS-MODEL.CORE-02](MODEL.CORE.md)).
- `reqman-layout`: the layered layout of graphs and diagrams.
- `reqman-codemodel`: the model of code and its format ([SDS-CODE.MODEL-01](CODE.MODEL.md)).
- `reqman-store`: the tables of the store and their queries, for PostgreSQL and SQLite, with the job queue and the events.
- `reqman-git`: the reading and writing of repositories: revisions, commits, branches, fetches and pushes.
- `reqman-code`: the citation scan, the reader of Rust and the host of language extensions.
- `reqman-publish`: the rendering of documents, and the runs of LaTeX that set and draw them.
- `reqman-service`: the HTTP API, the event channel, the job runner and the sync workers.
- `reqman-mcp`: the MCP server.
- `reqman-api`: the client of the HTTP API, generated from its OpenAPI document, which the front end, the commands, the MCP server and the tests use.
- `reqman-cli`: the `reqman` program, one executable that holds the service, the MCP server and the commands.
- `reqman-ui`: the front end; `reqman-desktop`: the Tauri shell around it.
- `reqman-build`: the library that the build script of a specification's package calls ([SDS-MODULE.PACKAGE-01](MODULE.PACKAGE.md)).

**Invariants:**

- `reqman-core`, `reqman-layout` and `reqman-codemodel` depend on no crate that reads files, opens connections, starts threads or reads the clock, and build for the `wasm32-unknown-unknown` target as well as for each platform.
- Only `reqman-desktop` depends on Tauri's crates, and no crate depends on `reqman-desktop`.
- No crate that the front end compiles depends on `reqman-store`, `reqman-git`, `reqman-code` or `reqman-service`.
- The workspace's toolchain file names a stable release of the Rust compiler, and no crate enables a feature that only nightly releases offer ([REQ-ARCH.STABLE-01](../REQ/ARCH.STABLE.md)).

Continuous integration builds the three crates for WebAssembly, and compares the dependency graph that Cargo's metadata gives with these invariants.
