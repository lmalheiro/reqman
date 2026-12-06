---
version: 1
status: draft
title: Copies kept verbatim
relationships:
  deriveReqt:
  - HLR-IMPACT.COPIES-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a change set would leave a copy whose title or body differs from its master's, THEN reqman shall reject the change set.

*Rationale:* a copy altered alone would no longer be one. A change set that makes an artifact differ from its master can remove the copies relationship as well.
