---
version: 1
status: draft
title: Other specification in place
relationships:
  deriveReqt:
  - HLR-EDIT.SWITCH-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user opens or starts a specification in reqman's desktop client, reqman shall display that specification in place of the one on display.

The desktop client alone turns to another specification. The web client and a shared editor serve the one specification that their service was started with, to users who may not reach the machine's other files: the derived requirements may reserve an operation to the desktop client ([HLR-ARCH.WEB-01](../HLR/ARCH.WEB.md)). The unsaved edits of the specification left stay kept ([HLR-EDIT.KEPT-01](../HLR/EDIT.KEPT.md)), and come back when it is displayed again.

*Rationale:* one window for one specification at a time keeps the client as simple as it is at its start, and an author who turns back finds their work as they left it.
