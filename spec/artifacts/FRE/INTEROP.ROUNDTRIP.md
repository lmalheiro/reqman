---
version: 1
status: draft
title: Artifacts matched on return
relationships:
  deriveReqt:
  - HLR-INTEROP.EXCHANGE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall match each artifact that comes back from another tool to the artifact that it left as, taking the alterations made in the other tool as one change set.

*Rationale:* a round trip then keeps each artifact's history, and the alterations are reviewed as any change set is.
