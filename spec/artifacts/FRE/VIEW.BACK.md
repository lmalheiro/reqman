---
version: 1
status: draft
title: Back to what was displayed
relationships:
  deriveReqt:
  - HLR-VIEW.VISITS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user goes back in a client, reqman shall display again the artifact or narrative section that the client displayed before the one that it displays.

It comes back in the view in which the client left it, the extent of the graph included ([FRE-VIEW.ADDRESS-01](VIEW.ADDRESS.md)). Views that display nothing, the same artifact or section again, or one that the specification no longer holds are passed over. The way back reaches at least the last fifty views of the client.

*Rationale:* a reader goes back to what they read, not through each turn that they gave the graph.
