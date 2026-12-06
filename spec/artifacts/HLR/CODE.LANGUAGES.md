---
version: 1
status: draft
title: Languages added by extension
coverage:
  deriveReqt:
  - REQ
  satisfy:
  - ADR-CODE.PLUGINS-01: "Choose how a programming language is added to the source-code views: for instance WebAssembly components that the service or the desktop client runs, separate processes that speak a code-intelligence protocol such as the Language Server Protocol, code indexes in a format such as SCIP, or grammars for a general parser such as tree-sitter. Define the model of code, independent of its language, that every extension delivers to the views."
---

reqman shall let an operator add a programming language to those its source-code views read, without a new release of reqman.

*Rationale:* the stakeholder asks for an architecture of plugins, so that languages beyond Rust ([HLR-CODE.RUST-01](CODE.RUST.md)) can be added as projects need them, by reqman's developers or by others.
