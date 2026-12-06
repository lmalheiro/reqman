---
version: 1
status: draft
title: Agents revoked
relationships:
  deriveReqt:
  - HLR-TENANT.DELEGATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user revokes an agent's right to act on the user's behalf, reqman shall refuse the agent's requests from its next request.
