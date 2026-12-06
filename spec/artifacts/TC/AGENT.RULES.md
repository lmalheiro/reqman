---
version: 1
status: draft
title: Rules served to agents
relationships:
  verify:
  - FRE-AGENT.RULEDOC-01
  - FRE-AGENT.RULEBLOCK-01
coverage:
  satisfy:
  - IMP
---

**Method:** surfaces.

**Steps:**

1. As an agent, request the project's authoring rules. Expect each rule with its explanation, an example of a breach and one of its fix ([FRE-AGENT.RULEDOC-01](../FRE/AGENT.RULEDOC.md)), and whether it blocks a change ([FRE-AGENT.RULEBLOCK-01](../FRE/AGENT.RULEBLOCK.md)).
2. Mark a rule as blocking in an accepted change set, and request the rules again. Expect that rule returned as blocking ([FRE-AGENT.RULEBLOCK-01](../FRE/AGENT.RULEBLOCK.md)).
