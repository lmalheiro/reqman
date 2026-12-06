---
version: 1
status: draft
title: Only humans settle conflicts
relationships:
  deriveReqt:
  - HLR-CONFLICT.RECORD-01
  - HLR-CONFLICT.CANDIDATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF an agent records the confirmation, the dismissal or the resolution of a conflict, THEN reqman shall refuse the record.

*Rationale:* [HLR-CONFLICT.RECORD-01](../HLR/CONFLICT.RECORD.md) keeps a conflict open until a human user records its resolution, and [HLR-CONFLICT.CANDIDATE-01](../HLR/CONFLICT.CANDIDATE.md) keeps a candidate until a human user decides on it. In the bootstrap release, where records enter the repository as files, refusing the record is rejecting the change set that holds it.
