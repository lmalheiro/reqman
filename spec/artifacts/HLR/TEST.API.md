---
version: 1
status: draft
title: Automated interface tests
coverage:
  deriveReqt:
  - REQ
  satisfy:
  - ADR-TEST.TOOLS-01: Choose the tools with which reqman's tests drive its programmatic interfaces, and how continuous integration shows that every operation the interfaces describe has tests.
---

The reqman development project shall verify each operation that a release of reqman offers through its programmatic interfaces with automated tests that continuous integration runs on every change to reqman's repository.

reqman's programmatic interfaces are the interface for agents ([HLR-AGENT.ACCESS-01](AGENT.ACCESS.md)) and the interface through which the clients reach the service ([HLR-ARCH.TIERS-01](ARCH.TIERS.md)).

*Rationale:* the stakeholder's decision, from the bootstrap release on. The interface for agents offers every operation that a client offers, so tests through it verify most of reqman's behaviour without a graphical interface. Agents depend on that interface alone, and cannot work around a defect in it as a person at a screen might.
