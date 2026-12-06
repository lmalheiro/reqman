---
version: 1
status: draft
title: Rust in the model of code
relationships:
  satisfy:
  - ADR-CODE.RUST-01
  trace:
  - SDS-CODE.MODEL-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman's own reader of Rust, built on the crates of rust-analyzer, writes the model of code as follows ([ADR-CODE.RUST-01](../ADR/CODE.RUST.md)).

**Elements:**

- Each crate of the Cargo workspace is a package, with its edition and its dependencies as Cargo's metadata gives them; the crates from outside the workspace are packages from outside ([FRE-CODE.CARGO-01](../FRE/CODE.CARGO.md)).
- Each module of a crate is a module, whose dependencies are the modules whose items its paths and imports name.
- Structs and enums are classes, with an enum's variants among its members; traits are interfaces; each implementation of a trait for a type is a realisation; and each field whose type the diagram shows is an association, whose multiplicity follows from `Option` and from the collections of the standard library ([FRE-CODE.CLASSMAP-01](../FRE/CODE.CLASSMAP.md)).
- `pub` items are public; `pub(crate)` and `pub(super)` items have package visibility; the rest are private ([FRE-CODE.MEMBERS-01](../FRE/CODE.MEMBERS.md)).
- A call through a trait object, a generic bound or a function pointer reaches the trait's method or the function type, and lists the implementations in the workspace that it may reach ([FRE-CODE.DYNCALL-01](../FRE/CODE.DYNCALL.md)).
- `if`, `if let`, `match` and `let else` are branch frames, and `loop`, `while` and `for` are loop frames, each with its condition or pattern as written ([FRE-CODE.FRAGMENTS-01](../FRE/CODE.FRAGMENTS.md)).

**Invariants:** code that a procedural macro or a build script generates is listed among the omissions, with the file and line of the macro's call or of the build script, since reading it would mean running the project's code.
