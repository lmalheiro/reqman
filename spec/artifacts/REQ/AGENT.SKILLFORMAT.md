---
version: 1
status: draft
title: Skills within the open format
relationships:
  deriveReqt:
  - HLR-AGENT.SKILLAGENTS-01
  - ADR-AGENT.SKILLS-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

Each skill that reqman installs shall conform to the specification of the Agent Skills format, with no field outside those that this specification defines.

*Rationale:* the format is what the agents of several makers share ([ADR-AGENT.SKILLS-01](../ADR/AGENT.SKILLS.md)). Some have added fields and placeholders of their own, which another passes over or takes for text.
