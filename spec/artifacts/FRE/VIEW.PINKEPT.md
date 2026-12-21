---
version: 1
status: draft
title: Pins kept for each user
relationships:
  deriveReqt:
  - HLR-VIEW.PINS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall keep each user's pins of a specification from one session of a client to the next.

A user sees their own pins alone. A pin names an artifact without its version, so it leads to the artifact's latest one.

*Rationale:* a reader's pins mark where they stand in their work, which lasts longer than a session. Another user's would only be in the way.
