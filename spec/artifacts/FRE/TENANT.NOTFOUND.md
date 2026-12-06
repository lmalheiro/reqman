---
version: 1
status: draft
title: Refusals reveal nothing
relationships:
  deriveReqt:
  - HLR-TENANT.ISOLATION-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman refuses a request for a project of an account of which the user is not a member, reqman shall answer as it answers a request for a project that does not exist.

*Rationale:* a different answer would tell the user that the project exists, which is already something about another account.
