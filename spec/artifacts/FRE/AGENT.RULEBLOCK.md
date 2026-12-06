---
version: 1
status: draft
title: Blocking rules marked
relationships:
  deriveReqt:
  - HLR-AGENT.GUIDANCE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN an agent requests the authoring rules of a project, reqman shall return with each rule whether it blocks a change.

*Rationale:* an agent then knows which breaches would fail its change in continuous integration.
