---
version: 1
status: draft
stereotype: designConstraint
title: Rust as implementation language
coverage:
  deriveReqt:
  - REQ
---

The reqman development project shall write reqman's source code in Rust, except formal-verification models and proofs, behaviour-driven development scenarios, the markup, style sheets and glue code that a client platform needs around Rust code, database schemas and queries, and build and deployment scripts.

*Rationale:* a constraint the stakeholder sets. The exceptions leave room for the domain-specific languages of formal-verification and behaviour-driven development tools, with which the stakeholder expects reqman to be verified, and for what a platform or a tier cannot take in Rust. Two appendices describe such languages: [the TLA+ appendix](../../sections/formal-verification-with-tla.md), for models of a design, and [the Charon and Aeneas appendix](../../sections/rust-verification-with-charon-and-aeneas.md), for proofs about the Rust code itself. Extensions that others write for reqman, such as support for a language ([HLR-CODE.LANGUAGES-01](CODE.LANGUAGES.md)), are not reqman's source code.
