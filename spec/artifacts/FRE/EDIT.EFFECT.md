---
version: 1
status: draft
title: Effect shown before saving
relationships:
  deriveReqt:
  - HLR-IMPACT.REFERENCES-01
  - HLR-EDIT.VALIDATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHILE a human user edits an artifact, reqman shall show what saving the edit would do: the identifier that the artifact would have, the number of references to it that would follow and of files that hold them, and the number of breaches that the edit would settle or bring in.

*Rationale:* an edit of one artifact reaches others, through the references that follow its version ([HLR-IMPACT.REFERENCES-01](../HLR/IMPACT.REFERENCES.md)) and through the rules that join artifacts ([HLR-EDIT.VALIDATE-01](../HLR/EDIT.VALIDATE.md)). Its author decides whether to save it, and so must know how far it reaches first.
