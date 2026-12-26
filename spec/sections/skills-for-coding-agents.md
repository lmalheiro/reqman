---
title: Skills for Coding Agents
---

A skill teaches a coding agent one kind of task. It is a directory of instructions, with the scripts and reference texts that they need. The stakeholder asks that reqman install and update, in a project's repository, the skills with which LLMs write, edit and check requirements ([HLR-AGENT.SKILLS-01](../artifacts/HLR/AGENT.SKILLS.md), [HLR-AGENT.SKILLUPDATE-01](../artifacts/HLR/AGENT.SKILLUPDATE.md)). Two ways could make them serve any LLM ([HLR-AGENT.SKILLAGENTS-01](../artifacts/HLR/AGENT.SKILLAGENTS.md)): a standard that several share, or asking for the target LLM at each installation and update. This appendix describes both as background for the decision (ADR-AGENT.SKILLS-01); it decides nothing.

In short, there is such a standard. Claude Code and Codex read it, and so do agents for DeepSeek, Kimi and Qwen. It settles what a skill looks like, but not where a repository keeps it, nor how it is updated. So reqman still has to know which agents a project uses, and can ask its user. It need not know their models: the agent finds and loads a skill, whichever model it runs.

[An Open Format](skills-for-coding-agents.an-open-format.md)

[Where the Agents Look](skills-for-coding-agents.where-the-agents-look.md)

[Asking for the Target](skills-for-coding-agents.asking-for-the-target.md)

[Keeping Skills Up to Date](skills-for-coding-agents.keeping-skills-up-to-date.md)

[reqman's Skills Today](skills-for-coding-agents.reqman-s-skills-today.md)

[For the Decision](skills-for-coding-agents.for-the-decision.md)
