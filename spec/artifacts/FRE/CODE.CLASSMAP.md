---
version: 1
status: draft
title: Rust items as UML classifiers
relationships:
  deriveReqt:
  - HLR-CODE.UML-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall draw Rust code in a UML class diagram with its structs and enums as classes, its traits as interfaces, each implementation of a trait as a realization, and each field whose type the diagram displays as an association with that type.
