---
version: 1
status: draft
title: Changed files noticed
relationships:
  deriveReqt:
  - HLR-INTEROP.VCS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a file of a specification that a client displays changes outside reqman, reqman shall display in the client what the files then hold.

An unsaved edit stays as its author left it. If the artifact that it alters has changed, the author reconciles the two before the edit is saved ([HLR-COLLAB.CONCURRENT-01](../HLR/COLLAB.CONCURRENT.md)).

*Rationale:* developers and agents change the files with the tools that they use already, while a client is open beside them. A client that went on showing an earlier state would mislead its user.
