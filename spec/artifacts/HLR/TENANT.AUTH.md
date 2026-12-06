---
version: 1
status: draft
title: Authenticated users and agents
coverage:
  deriveReqt:
  - FRE-TENANT.AGENTCRED-01: Settle that an agent authenticates with a credential of its own, issued for the human user it acts for, never with that user's.
  - FRE-TENANT.EXPIRY-01: End a session after a period without requests that the operator sets.
  satisfy:
  - ADR
---

The reqman service shall authenticate the sender of every request, human user or agent, before serving the request.
