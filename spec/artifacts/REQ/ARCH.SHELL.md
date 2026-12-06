---
version: 1
status: draft
title: Shell reached through one interface
relationships:
  deriveReqt:
  - HLR-ARCH.ONECODE-01
  - ADR-ARCH.CLIENTS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The views of the clients shall reach the desktop shell only through a Rust interface that the web client also implements.

*Rationale:* [HLR-ARCH.ONECODE-01](../HLR/ARCH.ONECODE.md) compiles each view of the desktop client unchanged for a browser. With one front end in two hosts ([ADR-ARCH.CLIENTS-01](../ADR/ARCH.CLIENTS.md)), a view that called the shell directly would not run in a browser. Behind one interface, the web client provides what a browser can, and declines the rest.
