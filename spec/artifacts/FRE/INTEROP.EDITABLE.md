---
version: 1
status: draft
title: Files editable as text
relationships:
  deriveReqt:
  - HLR-INTEROP.VCS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall keep the files of a specification readable and editable in a text editor, without any other tool.

*Rationale:* developers and agents can then change the specification outside reqman, with the tools they already use ([HLR-INTEROP.EXTERNAL-01](../HLR/INTEROP.EXTERNAL.md)).
