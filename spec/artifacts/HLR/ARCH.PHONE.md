---
version: 1
status: draft
title: Web client on a phone
coverage:
  refine:
  - UC-TENANT.REMOTE-01: Show a developer reading and editing a specification from a phone.
  deriveReqt:
  - REQ-ARCH.NARROW-01: Settle the narrowest window in which the web client offers its operations.
  - REQ-ARCH.TOUCH-01: Settle that no operation takes more than a finger.
  satisfy:
  - ADR-VIEW.WORKSPACE-01: Decide how the parts of a client that stand side by side on a workstation share the window of a phone.
---

The web client shall let a human user perform on the touch screen of a phone every operation that it offers.

*Rationale:* the stakeholder asks to reach a specification from a phone. The window of a phone is a fraction as wide as a workstation's, and a finger neither hovers nor has a second button.
