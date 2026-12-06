---
version: 1
status: draft
title: Automated client tests
coverage:
  deriveReqt:
  - REQ
  satisfy:
  - ADR-TEST.TOOLS-01: Choose the tools with which reqman's tests drive the graphical interface of each client, on each operating system the client runs on.
  - ADR-ARCH.CLIENTS-01: Weigh how far each client technology lets automated tests drive its graphical interface and read what it displays.
---

The reqman development project shall verify each client of a release of reqman with automated tests that drive the client's graphical interface as a human user does, and that continuous integration runs on every change to reqman's repository.

*Rationale:* the stakeholder's decision, from the bootstrap release on. Tests through the programmatic interfaces ([HLR-TEST.API-01](TEST.API.md)) do not see what a client displays, nor how it answers the keyboard and the pointer. Since those tests verify most of reqman's behaviour, the client tests can aim at what only a client does: display and interaction.
