---
version: 1
status: draft
title: Views of Rust source code
coverage:
  deriveReqt:
  - FRE-CODE.CARGO-01: "Settle what packages and modules are for Rust: the crates of a Cargo workspace and the modules of each, in every edition of Rust that the stable compiler accepts."
  - FRE-CODE.PARTIAL-01: "Settle what happens when part of the code cannot be read: the views are drawn from the rest, and the part left out is reported."
---

reqman shall draw its source-code views from source code written in Rust.

*Rationale:* Rust is the first language the stakeholder requires, and the language of reqman itself ([HLR-ARCH.RUST-01](ARCH.RUST.md)), so reqman's own code is the first governed system these views show. Further languages come as extensions ([HLR-CODE.LANGUAGES-01](CODE.LANGUAGES.md)).
