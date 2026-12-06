---
version: 1
status: draft
title: Use cases as acceptance tests
coverage:
  deriveReqt:
  - REQ
  satisfy:
  - ADR-TEST.TOOLS-01: Choose the behaviour-driven development tool in which the scenarios are written, and the interface through which each scenario drives reqman.
---

The reqman development project shall verify, by an automated behaviour-driven scenario that continuous integration runs on every change to reqman's repository, each use case flow that a release of reqman can carry out.

A use case flow is the main flow of a use case of reqman's specification, or one of its alternative flows.

*Rationale:* the stakeholder expects reqman to be verified with behaviour-driven development tools ([HLR-ARCH.RUST-01](ARCH.RUST.md)), and decided that reqman's automated tests start with the bootstrap release. The use cases already state their flows step by step, as such scenarios do. Each scenario carries out a test case that verifies its use case, and cites it, so that reqman traces it ([HLR-CODE.TRACE-01](CODE.TRACE.md)).
