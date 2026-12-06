---
version: 1
status: draft
title: Reading a Rust workspace
relationships:
  verify:
  - FRE-CODE.CARGO-01
  - FRE-CODE.CLASSMAP-01
  - FRE-CODE.MEMBERS-01
  - SDS-CODE.RUSTMAP-01
  - FDS-CODE.RUSTREAD-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of `reqman-code`; client, for the members of a class.

**Setup:** a Cargo workspace of crates in each edition that the stable compiler accepts, with vendored dependencies; structs, enums, traits and implementations, with fields of types `Option` and `Vec`, and items of each visibility; a declarative macro that defines a function; a procedural macro; a build script that writes a file when it runs; and a file that does not parse.

**Steps:**

1. Read the workspace. Expect each crate as a package, with its edition and dependencies, the vendored crates as packages from outside, and each module of a crate as a module ([FRE-CODE.CARGO-01](../FRE/CODE.CARGO.md), [SDS-CODE.RUSTMAP-01](../SDS/CODE.RUSTMAP.md)).
2. Expect structs and enums as classes, traits as interfaces, each implementation of a trait as a realisation, and each field whose type is shown as an association, of multiplicity zero or one for `Option` and many for `Vec` ([FRE-CODE.CLASSMAP-01](../FRE/CODE.CLASSMAP.md), [SDS-CODE.RUSTMAP-01](../SDS/CODE.RUSTMAP.md)).
3. In the class view, show and hide the fields and methods of a class. Expect them shown with their visibility: public, package or private ([FRE-CODE.MEMBERS-01](../FRE/CODE.MEMBERS.md)).
4. Expect the function that the declarative macro defines in the model; the procedural macro, the build script and the file that does not parse among the omissions, with their files and lines; and no file written by the build script ([FDS-CODE.RUSTREAD-01](../FDS/CODE.RUSTREAD.md), [SDS-CODE.RUSTMAP-01](../SDS/CODE.RUSTMAP.md)).
5. Read the workspace again at the same revision. Expect the model from the cache, without a new reading ([FDS-CODE.RUSTREAD-01](../FDS/CODE.RUSTREAD.md)).
