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

The reqman development project shall try the skills of each release of reqman, before it publishes that release, with each of these coding agents:

- Claude Code, with a model of Anthropic's;
- Codex, with a model of OpenAI's;
- Qwen Code, with an open-weight model of Qwen's.

A trial has the agent write, edit and check artifacts of the same specification, without being told of the skills ([TC-AGENT.SKILLTRIAL-01](../TC/AGENT.SKILLTRIAL.md)). A release whose skills are those of the release before takes no new trial.

*Rationale:* [HLR-AGENT.SKILLAGENTS-01](../HLR/AGENT.SKILLAGENTS.md) asks for skills that serve any maker and any model. The stakeholder named Claude Code, Codex, and agents with open-weight models such as DeepSeek, Kimi or Qwen, of which one stands for the others. The agents, and what they do with a skill, change faster than reqman's releases.
