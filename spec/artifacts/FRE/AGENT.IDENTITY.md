---
version: 1
status: draft
title: What identifies an agent
relationships:
  deriveReqt:
  - HLR-AGENT.PROVENANCE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall identify an agent by the credential with which it authenticates, recording with that identity the name and the version that the agent declares.

*Rationale:* the credential is issued to the agent for its human user ([FRE-TENANT.AGENTCRED-01](TENANT.AGENTCRED.md)), so it identifies both. The declared name and version tell which program made a change, which a credential cannot.
