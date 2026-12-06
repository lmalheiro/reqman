---
version: 1
status: draft
title: Refusals explained
relationships:
  deriveReqt:
  - HLR-AGENT.ACCESS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF reqman refuses a request that an agent makes in a project that the agent may read, THEN reqman shall return the reason, naming the rule or the role that refused it.

*Rationale:* the agent can then correct its request, or ask its human user for the role. Outside the projects it may read, an agent learns nothing ([FRE-TENANT.NOTFOUND-01](TENANT.NOTFOUND.md)).
