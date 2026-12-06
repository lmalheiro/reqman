---
version: 1
status: draft
title: Rules explained with examples
relationships:
  deriveReqt:
  - HLR-AGENT.GUIDANCE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN an agent requests the authoring rules of a project, reqman shall return each rule with its explanation, an example of a breach, and an example of its fix.

*Rationale:* the `req-writing` and `req-checking` skills teach their rules so, and agents follow a rule better for seeing it applied.
