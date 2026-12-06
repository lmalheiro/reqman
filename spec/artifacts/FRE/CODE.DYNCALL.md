---
version: 1
status: draft
title: Calls resolved at run time
relationships:
  deriveReqt:
  - HLR-CODE.SEQUENCE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall show in a sequence diagram each call that is resolved only at run time as a call to the trait, or the function type, through which it is made, listing the implementations that it may reach.

*Rationale:* the code does not say which implementation runs. Listing those it may reach shows the reader where to look, and the diagram does not guess.
