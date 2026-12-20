---
version: 1
status: draft
title: From a breach to its place
relationships:
  deriveReqt:
  - HLR-CHECK.STRUCTURE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user selects a breach in a client, reqman shall display the place where the breach lies: the attribute, the relationship, the obligation or the passage of the body of its artifact, or the text of its section.

Of a breach in the source code, reqman names the file and the line. A client on the machine that holds the files opens them there.
