---
version: 1
status: draft
title: Checks that do not end
relationships:
  deriveReqt:
  - HLR-FORMAL.CHECK-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF the check of a formal model or a proof runs longer than the time that the project sets, THEN reqman shall stop the check and report it as failed by time-out.

*Rationale:* a model checker can run for days on a model whose states grow without bound, and a proof assistant's automated tactics may not end.
