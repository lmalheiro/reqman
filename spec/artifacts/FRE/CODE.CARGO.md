---
version: 1
status: draft
title: Crates and modules of Rust
relationships:
  deriveReqt:
  - HLR-CODE.RUST-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall take as the packages of Rust code the crates of its Cargo workspace, and as their modules the modules of each crate, in every edition of Rust that the stable compiler accepts.
