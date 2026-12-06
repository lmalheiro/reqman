---
version: 1
status: draft
title: Extensions in a sandbox
relationships:
  deriveReqt:
  - HLR-CODE.LANGUAGES-01
  - ADR-CODE.PLUGINS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

reqman shall run each language extension with read access to the files of the repository that the extension reads, and with no other access to the machine or to the network.

*Rationale:* others than reqman's developers write extensions ([HLR-CODE.LANGUAGES-01](../HLR/CODE.LANGUAGES.md)), and a service that serves several accounts runs them on code that other accounts must not see ([HLR-TENANT.ISOLATION-01](../HLR/TENANT.ISOLATION.md)). A WebAssembly component reaches only what it is given ([ADR-CODE.PLUGINS-01](../ADR/CODE.PLUGINS.md)).
