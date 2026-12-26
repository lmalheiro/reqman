---
version: 1
status: draft
title: Agents that try the skills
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

WHEN the stakeholder asks for a trial of reqman's skills, the reqman development project shall try the skills of the latest release of reqman with each of these coding agents:

- Claude Code, with a model of Anthropic's;
- Codex, with a model of OpenAI's;
- Qwen Code, with an open-weight model of Qwen's.

A trial has the agent write, edit and check artifacts of the same specification, without being told of the skills ([TC-AGENT.SKILLTRIAL-01](../TC/AGENT.SKILLTRIAL.md)). Until the stakeholder asks for one, the skills are taken to work with each of these agents.

*Rationale:* [HLR-AGENT.SKILLAGENTS-01](../HLR/AGENT.SKILLAGENTS.md) asks for skills that serve any maker and any model. The stakeholder named Claude Code, Codex, and agents with open-weight models such as DeepSeek, Kimi or Qwen, of which one stands for the others. A trial with Codex or with Qwen Code takes an account or a model of its own, and on 26 December 2026 the stakeholder chose to go without trials for now. The agents, and what they do with a skill, change faster than reqman's releases, so an earlier trial does not stand for a new one.
