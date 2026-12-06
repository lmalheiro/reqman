---
version: 1
status: draft
title: Modules of the core library
relationships:
  verify:
  - SDS-MODEL.CORE-01
coverage:
  satisfy:
  - IMP
---

**Method:** inspection, with scripted steps; crate tests of the core library.

**Steps:**

1. List the library's modules. Expect those of the design, each with its role ([SDS-MODEL.CORE-01](../SDS/MODEL.CORE.md)).
2. List the crates on which the library depends, and search its code for the use of files, the network, the clock, the environment, random numbers and threads. Expect only the crates of an allowed list kept in the repository, and no such use ([SDS-MODEL.CORE-01](../SDS/MODEL.CORE.md)).
3. Run the library's tests on three targets, recording each output: x86-64, arm64 and WebAssembly, as `wasm32-unknown-unknown`. Expect the outputs equal, byte for byte, on the three targets ([SDS-MODEL.CORE-01](../SDS/MODEL.CORE.md)).
4. Call each public function twice with the same inputs, built in two different orders. Expect equal outputs, with each collection in its defined order ([SDS-MODEL.CORE-01](../SDS/MODEL.CORE.md)).
5. Apply a change set of one edit to the states of specifications of 1,000 and of 100,000 artifacts, counting the memory allocated. Expect the two counts within a factor of four of each other, although one state is a hundred times the other ([SDS-MODEL.CORE-01](../SDS/MODEL.CORE.md)).
