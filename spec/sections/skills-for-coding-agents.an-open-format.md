---
title: An Open Format
---

Anthropic published the format of its skills as an open standard, Agent Skills, in December 2025. In October 2026 it gave the standard to the Agentic AI Foundation, the part of the Linux Foundation that also holds the Model Context Protocol and AGENTS.md. Since November 2026, written rules leave changes of the format to maintainers who are to come from more than one organisation. The standard's website listed 46 products that read the format when this appendix was written.

A skill in this format is a directory with a file `SKILL.md`, which starts with fields and goes on with the instructions, in Markdown. Two fields are required: `name`, which is also the name of the directory, and `description`, which says what the skill does and when to use it. Four are optional: `license`, `compatibility`, `metadata` and `allowed-tools`. Scripts and reference texts lie in the same directory, and the instructions name them by their path from there. An agent knows the name and the description of each skill from its start. It reads the instructions when a task calls for the skill, and the other files when the instructions do.

The format leaves three things open:

- **Where skills lie.** Its guide for the makers of agents names the directory `.agents/skills` of a repository, but only as a convention that many follow.
- **How a skill is updated.** No field is defined for a skill's version or origin. The free field `metadata` can hold both, and proposals to settle how have been open since December 2025.
- **Which tools a skill may use without asking.** The field `allowed-tools` names them, but it is experimental, and its support varies between agents.
