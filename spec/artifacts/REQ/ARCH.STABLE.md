---
version: 1
status: draft
title: Stable Rust only
relationships:
  deriveReqt:
  - HLR-ARCH.RUST-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The reqman development project shall build reqman's Rust code with stable releases of the Rust compiler.

*Rationale:* [HLR-ARCH.RUST-01](../HLR/ARCH.RUST.md) makes Rust reqman's language. Stable releases go on compiling the code that they compiled once, where the features of nightly releases may change or vanish, so that each release of reqman can be built again later, by its developers and by the distributions that package it ([REQ-ARCH.DEBPKG-01](ARCH.DEBPKG.md)).
