---
version: 1
status: draft
title: Reading a Rust workspace
relationships:
  satisfy:
  - ADR-CODE.RUST-01
  trace:
  - SDS-CODE.RUSTMAP-01
  - FDS-ARCH.JOBQUEUE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The service reads a Rust workspace at a revision into the model of code, as a job ([ADR-CODE.RUST-01](../ADR/CODE.RUST.md)).

**Steps:**

1. Check the revision out into a directory of the job's, and run `cargo metadata` on it, with the sources of the dependencies taken from the project's vendor directory, or fetched into a cache that the service keeps by their checksums.
2. Load the workspace into rust-analyzer's analysis without building it. Declarative macros are expanded; procedural macros and build scripts, which would run the project's code, are not.
3. Walk each crate of the workspace, module by module, and write its packages, modules, types and functions as [SDS-CODE.RUSTMAP-01](../SDS/CODE.RUSTMAP.md) maps them.
4. Walk the body of each function: resolve each call through rust-analyzer's semantic analysis, and write each branch and loop as a frame around the calls inside it.
5. List among the omissions each file that failed to parse, and each macro call or build script whose output was not expanded.

**Invariants:** the model of a repository at a revision is cached by the revision and the reader's release, and read again only when one of the two changes.
