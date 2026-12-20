---
version: 1
status: draft
title: Crates of the workspace
relationships:
  verify:
  - SDS-ARCH.CRATES-02
  - REQ-ARCH.STABLE-01
coverage:
  satisfy:
  - IMP
---

**Method:** inspection, with scripted steps that continuous integration runs.

**Steps:**

1. List the workspace's crates. Expect those of the design, each with its role ([SDS-ARCH.CRATES-02](../SDS/ARCH.CRATES.md)).
2. Compare the dependency graph that Cargo's metadata gives with the design's invariants. Expect no dependency that they forbid ([SDS-ARCH.CRATES-02](../SDS/ARCH.CRATES.md)).
3. Build `reqman-core`, `reqman-layout` and `reqman-codemodel` for `wasm32-unknown-unknown`. Expect each built ([SDS-ARCH.CRATES-02](../SDS/ARCH.CRATES.md)).
4. Read the toolchain file, and search the crates for features that only nightly releases offer. Expect a stable release named, and no such feature; build the workspace with that release alone, and expect it built ([REQ-ARCH.STABLE-01](../REQ/ARCH.STABLE.md)).
