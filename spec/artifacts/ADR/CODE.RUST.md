---
version: 1
status: draft
title: Rust read with rust-analyzer
relationships:
  satisfy:
  - FRE-CODE.CARGO-01
  - FRE-CODE.CLASSMAP-01
  - FRE-CODE.MEMBERS-01
  - FRE-CODE.DYNCALL-01
  - FRE-CODE.FRAGMENTS-01
  trace:
  - ADR-CODE.PLUGINS-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** reqman reads Rust code with the libraries of rust-analyzer, which its project publishes as crates, built into the service. It writes the same model of code as the extensions ([ADR-CODE.PLUGINS-01](CODE.PLUGINS.md)).

- The packages are the crates of the Cargo workspace, which Cargo's metadata lists with their editions, their dependencies, and the crates from outside the workspace; the modules are each crate's modules ([FRE-CODE.CARGO-01](../FRE/CODE.CARGO.md)).
- Class diagrams draw structs and enums as classes, traits as interfaces, each implementation of a trait as a realisation, and each field whose type the diagram shows as an association ([FRE-CODE.CLASSMAP-01](../FRE/CODE.CLASSMAP.md)), with fields and methods and their visibility, which a user shows or hides ([FRE-CODE.MEMBERS-01](../FRE/CODE.MEMBERS.md)).
- Sequence diagrams follow the calls in a function's body, as rust-analyzer's semantic analysis resolves them. A call through a trait object, a generic bound or a function pointer is drawn as a call to the trait or the function type, listing the implementations it may reach ([FRE-CODE.DYNCALL-01](../FRE/CODE.DYNCALL.md)). Calls inside an if, a match or a loop are drawn inside a frame that names its condition ([FRE-CODE.FRAGMENTS-01](../FRE/CODE.FRAGMENTS.md)).

**Context:** [HLR-CODE.RUST-01](../HLR/CODE.RUST.md), [HLR-CODE.UML-01](../HLR/CODE.UML.md) and [HLR-CODE.SEQUENCE-01](../HLR/CODE.SEQUENCE.md). [The Charon and Aeneas appendix](../../sections/rust-verification-with-charon-and-aeneas.md) proposes Charon as a candidate.

**Alternatives:**

- Charon: the compiler's own view of the code, but it builds the crate with a pinned compiler, takes longer than a parse, has a format that is still changing, and loses syntax that a view shows, such as the kind of a loop.
- The JSON output of rustdoc: items as the compiler sees them, but an unstable format, and no function bodies.
- tree-sitter: syntax only ([ADR-CODE.PLUGINS-01](CODE.PLUGINS.md)).

**Consequences:** rust-analyzer reads every edition that the stable compiler accepts, without building the crates. Its resolution of calls is an editor's: exact for most code, with gaps where macros or build scripts generate code that it does not expand, which the views name as left out. The service needs Cargo and the sources of the crates' dependencies, which it fetches or finds in the project's vendor directory. Charon remains the route for proofs about Rust code ([ADR-FORMAL.LANGUAGES-01](FORMAL.LANGUAGES.md)).
