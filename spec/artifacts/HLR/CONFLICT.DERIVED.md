---
version: 1
status: draft
title: Derived ranges beyond the parent
coverage:
  deriveReqt:
  - FRE-CONFLICT.NARROWER-01: "Settle which ancestor a range is compared with: the nearest artifact up the chain of deriveReqt relationships that states a range of the same parameter."
---

IF an artifact allows values of a parameter outside the range that an artifact it derives from allows, THEN reqman shall report the pair as a candidate conflict.

*Rationale:* a derived artifact adds detail or constraint to its parent. Allowing what the parent forbids breaks the derivation, even where the two ranges overlap and [HLR-CONFLICT.PARAMETER-01](CONFLICT.PARAMETER.md) finds nothing.
