---
version: 1
status: draft
title: Idle sessions end
relationships:
  deriveReqt:
  - HLR-TENANT.AUTH-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall end a session after a period without requests that the operator sets.
