---
version: 1
status: draft
title: Context up, down or both
relationships:
  deriveReqt:
  - HLR-AGENT.CONTEXT-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall let an agent restrict the related artifacts that it requests to those up the chain from the artifact, to those down the chain, or to both, as [FRE-VIEW.DIRECTION-01](VIEW.DIRECTION.md) defines them.
