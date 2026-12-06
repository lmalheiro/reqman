---
version: 1
status: draft
title: Web client
coverage:
  deriveReqt:
  - REQ
  satisfy:
  - ADR
---

reqman shall provide a web client through which a human user can perform, from a web browser with no software to install, every operation that the high-level requirements give human users, except the operations that the derived requirements reserve to the desktop client.

The web client is the secondary client: it follows the desktop client, and shares its views ([HLR-ARCH.ONECODE-01](ARCH.ONECODE.md)). The stakeholder accepts a web client with fewer operations than the desktop client; work on a repository cloned on the user's workstation is the first candidate to reserve.
