---
version: 1
status: draft
title: Pin removed
relationships:
  deriveReqt:
  - HLR-VIEW.PINS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user unpins an artifact or a narrative section in a client, reqman shall remove its pin without changing what the client displays.

Each pin has a small cross that unpins its artifact or section, and the panel that displays a pinned one offers to unpin it.
