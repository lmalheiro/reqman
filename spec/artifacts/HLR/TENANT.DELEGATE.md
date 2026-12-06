---
version: 1
status: draft
title: Agents within their human's roles
coverage:
  refine:
  - UC-TENANT.ACCESS-01: Show an agent acting for a human user within that user's roles, and refused an operation beyond them.
  deriveReqt:
  - FRE-TENANT.AGENTSCOPE-01: Let a human user restrict an agent acting for them to fewer operations than their own roles allow.
  - FRE-TENANT.AGENTREVOKE-01: Let a human user revoke an agent's right to act for them, from the agent's next request.
---

IF an agent requests an operation that no role of the human user on whose behalf it acts allows, THEN reqman shall refuse the operation.

*Rationale:* an agent acts for a human user and never beyond them, so what the agent may do follows from that user's roles ([HLR-TENANT.ROLE-01](TENANT.ROLE.md)).
