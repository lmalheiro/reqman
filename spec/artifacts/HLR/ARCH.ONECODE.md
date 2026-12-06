---
version: 1
status: draft
stereotype: designConstraint
title: One code base for both clients
coverage:
  deriveReqt:
  - REQ
  satisfy:
  - ADR-ARCH.CLIENTS-01: "Choose the client technology through which both clients share their views: a WebAssembly front end that a desktop shell hosts in a web view, one code base built natively for the desktop and to WebAssembly for the web, or a toolkit that draws its own widgets on both. Weigh the largest graph each keeps fluid, rich-text editing and accessibility (see the appendix on client technology)."
---

The Rust code of each view of the desktop client shall also compile, unchanged, for a web browser.

*Rationale:* a constraint the stakeholder sets, with the desktop client first and the web client second. The views are the largest part of a client, the graphs of the VIEW and CODE domains above all; written once, they serve both clients, and the web client can follow the desktop client without a second implementation. In a web browser, Rust code runs as WebAssembly. [The appendix on client technology](../../sections/one-code-base-for-both-clients.md) checks that established Rust toolkits allow this, and what each way of doing it costs the graph and source-code views.
