---
version: 1
status: draft
title: Authoring rules for agents
coverage:
  deriveReqt:
  - FRE-AGENT.RULEDOC-01: Return each rule with its explanation, and an example of a breach and of its fix, as the req-writing and req-checking skills give them.
  - FRE-AGENT.RULEBLOCK-01: Return with each rule whether it blocks a change, so that an agent knows what fails continuous integration.
---

WHEN an agent requests the authoring rules of a project, reqman shall return the artifact types, the relationship rules and the writing rules the project has adopted.

*Rationale:* the `req-writing` and `req-checking` skills carry these rules today, outside the tool and the same for every project. Served by reqman, they are the rules of the project the agent works on.
