---
version: 1
status: draft
title: Client tests on every platform
relationships:
  deriveReqt:
  - HLR-TEST.GUI-01
  - ADR-TEST.TOOLS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

The reqman development project shall run the automated tests of each client on each operating system, and in each web browser, on which a requirement says that the client runs.

Those are, for the desktop client, the systems of [REQ-ARCH.OSLIST-01](ARCH.OSLIST.md), and Debian 13 alone in the bootstrap release ([HLR-SCOPE.BOOTSTRAP-01](../HLR/SCOPE.BOOTSTRAP.md)); for the web client, the browsers of [REQ-ARCH.BROWSERS-01](ARCH.BROWSERS.md).

*Rationale:* [HLR-TEST.GUI-01](../HLR/TEST.GUI.md) verifies each client through its graphical interface. The web engines of the operating systems and of the browsers differ ([ADR-ARCH.CLIENTS-01](../ADR/ARCH.CLIENTS.md)), so a test that passes on one shows nothing of the others ([ADR-TEST.TOOLS-01](../ADR/TEST.TOOLS.md)).
