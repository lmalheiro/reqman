---
version: 1
status: draft
title: Findings from any coding agent
relationships:
  verify:
  - REQ-AGENT.ANYAGENT-01
coverage:
  satisfy:
  - IMP
---

**Method:** surfaces, with two coding agents of different makers, one of which runs an open-weight model, such as Claude Code with Claude, and an equivalent tool with Qwen.

**Steps:**

1. Have each agent take the writing rules from reqman, check an artifact's statement against them, and record a finding of a breach that needs judgement. Expect each finding kept with its artifact, naming its rule, whichever agent recorded it ([REQ-AGENT.ANYAGENT-01](../REQ/AGENT.ANYAGENT.md)).
2. Search reqman's packages and code for a dependency on a coding agent, on a model or on its maker. Expect none.
