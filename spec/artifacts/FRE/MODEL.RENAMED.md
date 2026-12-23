---
version: 1
status: draft
title: A rename is no alteration
relationships:
  deriveReqt:
  - HLR-EDIT.RENAME-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall count neither a change of an artifact's type or SUBID, nor the update of a reference that follows such a change, as an alteration.

*Rationale:* a rename changes what an artifact is called, not what it says. As an alteration, it would give the artifact its next version ([HLR-MODEL.VERSION-01](../HLR/MODEL.VERSION.md)), and mark as suspect each artifact that relies on it ([FRE-IMPACT.MARK-02](IMPACT.MARK.md)), although none of them reads differently.
