---
version: 1
status: draft
title: Credentials of agents
relationships:
  deriveReqt:
  - HLR-TENANT.AUTH-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall authenticate an agent by a credential issued to the agent for the human user on whose behalf it acts, distinct from that user's own credential.

*Rationale:* the agent can then be identified ([FRE-AGENT.IDENTITY-01](AGENT.IDENTITY.md)), restricted ([FRE-TENANT.AGENTSCOPE-01](TENANT.AGENTSCOPE.md)) and revoked ([FRE-TENANT.AGENTREVOKE-01](TENANT.AGENTREVOKE.md)) without touching its human user's own access.
