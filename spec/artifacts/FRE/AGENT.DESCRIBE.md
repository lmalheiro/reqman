---
version: 1
status: draft
title: Operations described to agents
relationships:
  deriveReqt:
  - HLR-AGENT.ACCESS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall let an agent obtain, from its programmatic interface, a description of each operation, with its inputs and outputs.

*Rationale:* an agent then learns the interface from the interface itself, and keeps up with a new release of reqman without new instructions.
