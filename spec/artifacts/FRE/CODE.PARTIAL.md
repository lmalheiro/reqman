---
version: 1
status: draft
title: Views of partly read code
relationships:
  deriveReqt:
  - HLR-CODE.RUST-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF reqman cannot read part of the governed system's source code, THEN reqman shall draw the source-code views from the rest, naming the part left out.

*Rationale:* code that does not build yet, or that uses a construct that reqman does not read, should not leave the reader without any view.
