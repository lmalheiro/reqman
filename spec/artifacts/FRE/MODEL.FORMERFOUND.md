---
version: 1
status: draft
title: Artifacts found by former keys
relationships:
  deriveReqt:
  - HLR-EDIT.RENAME-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user asks for an artifact by a key that the artifact keeps as a former key, reqman shall give the artifact under its current identifier.

A user asks for an artifact by an address, a pin or a link of a client, or by a command or a tool that names it.

*Rationale:* what was written before a rename, such as a link in a message, a pin or the note of an agent, names the earlier key.
