---
version: 1
status: draft
title: Copies that differ
relationships:
  deriveReqt:
  - HLR-CHECK.STRUCTURE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman reports a copy whose title or body differs from its master's, reqman shall show the differences between the two, as it shows those between two versions of an artifact ([FRE-MODEL.DIFF-01](MODEL.DIFF.md)).

*Rationale:* reqman keeps copies verbatim ([FRE-IMPACT.COPYLOCK-01](IMPACT.COPYLOCK.md)), but a change made in the repository outside reqman can still alter a copy alone ([HLR-INTEROP.EXTERNAL-01](../HLR/INTEROP.EXTERNAL.md)).
