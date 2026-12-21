---
version: 1
status: draft
title: Forward after going back
relationships:
  deriveReqt:
  - HLR-VIEW.VISITS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user goes forward in a client, reqman shall display again the artifact or narrative section that the client displayed after the one that it displays, before the user went back.

It comes back in the view in which the client left it, and views are passed over as in going back ([FRE-VIEW.BACK-01](VIEW.BACK.md)). Displaying anything in another way after going back ends the way forward, as in a browser.
