---
version: 1
status: draft
title: Supported web browsers
relationships:
  deriveReqt:
  - HLR-ARCH.WEB-01
  - ADR-ARCH.CLIENTS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The web client shall run in the two latest major releases of Firefox, Chrome, Edge and Safari.

*Rationale:* a web client with no software to install ([HLR-ARCH.WEB-01](../HLR/ARCH.WEB.md)) runs in the browsers its users already have. The front end needs WebAssembly and WebGL2, which all four provide ([ADR-ARCH.CLIENTS-01](../ADR/ARCH.CLIENTS.md)). The list is an assumed answer ([Open Questions](../../sections/introduction.open-questions.md)).
