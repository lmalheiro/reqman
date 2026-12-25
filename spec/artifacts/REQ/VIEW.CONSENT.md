---
version: 1
status: draft
title: Consent to unconfined LaTeX
relationships:
  deriveReqt:
  - HLR-ARCH.STANDALONE-01
  - ADR-VIEW.CONSENT-01
  trace:
  - REQ-INTEROP.SANDBOX-01
coverage:
  satisfy:
  - FDS
  verify:
  - TC
---

IF the operating system does not hold LaTeX to the accesses that [REQ-INTEROP.SANDBOX-01](INTEROP.SANDBOX.md) allows, THEN reqman shall run LaTeX only on a specification that the user of the workstation started with reqman, or allowed reqman to draw.

*Rationale:* the stakeholder's answer of 25 December 2026. [REQ-INTEROP.SANDBOX-01](INTEROP.SANDBOX.md) stays what reqman is to reach on every system. Where a system does not hold LaTeX yet, as Windows does not, the macros of a specification can read any file of the user who has it drawn, and that user alone knows whether they trust the people who wrote it ([ADR-VIEW.CONSENT-01](../ADR/VIEW.CONSENT.md)).
