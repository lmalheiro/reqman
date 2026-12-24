---
version: 1
status: draft
title: Judgement from any coding agent
relationships:
  deriveReqt:
  - HLR-ARCH.STANDALONE-01
  - ADR-AGENT.PROTOCOL-01
coverage:
  satisfy:
  - SDS
  verify:
  - TC
---

reqman shall take the findings of the checks that need judgement from any coding agent that reaches its interfaces for agents, whichever model the agent runs.

*Rationale:* [HLR-ARCH.STANDALONE-01](../HLR/ARCH.STANDALONE.md) lets these checks rely on a coding agent that the user installs apart: Claude Code, Codex, or an equivalent tool, also with an open-weight model such as DeepSeek, Kimi or Qwen. reqman then depends on none of them. Each reaches it as any agent does, through the interfaces of [ADR-AGENT.PROTOCOL-01](../ADR/AGENT.PROTOCOL.md), from which it also takes the writing rules ([HLR-AGENT.GUIDANCE-01](../HLR/AGENT.GUIDANCE.md)), and its findings stay with their artifacts ([HLR-CHECK.FINDINGS-01](../HLR/CHECK.FINDINGS.md)).
