---
version: 1
status: draft
title: Skills for any coding agent
relationships:
  trace:
  - HLR-AGENT.SKILLS-01
  - HLR-ARCH.STANDALONE-01
coverage:
  refine:
  - UC-AGENT.SKILLS-01: Show a project whose developers use agents of two makers, each of which finds and follows the same skills.
  deriveReqt:
  - REQ-AGENT.SKILLAGENTS-01: "List the coding agents with which the skills are tried, and say when: Claude Code, Codex, and at least one that runs an open-weight model."
  - FRE-AGENT.SKILLTARGET-01: Settle how reqman learns which agents a project uses, at an installation and at an update, also where nobody is there to answer, and what it does for an agent that it does not know.
  satisfy:
  - ADR-AGENT.SKILLS-01: "Decide the form and the place of the skills: an open format that several agents read, a form made for each agent, or one that the target agent makes for itself."
---

reqman shall install skills that a coding agent can use, whichever maker it comes from and whichever model it runs.

An agent can use a skill when it finds the skill in the repository by itself, and follows it when a task calls for it. A derived requirement lists the agents with which the skills are tried. The stakeholder has named Claude Code, Codex, and agents that run an open-weight model such as DeepSeek, Kimi or Qwen ([HLR-ARCH.STANDALONE-01](ARCH.STANDALONE.md)).

*Rationale:* the stakeholder's request of 26 December 2026, for version 0.4 of reqman: skills for LLMs in general, through a standard that several share, or by asking for the target LLM at each installation and update. The developers of one project may use agents of several makers, and may change them. [The appendix on skills](../../sections/skills-for-coding-agents.md) describes the two ways; a decision chooses between them, or takes both.
