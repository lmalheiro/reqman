---
version: 1
status: draft
title: Agents that a project uses
relationships:
  deriveReqt:
  - HLR-AGENT.SKILLAGENTS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user requests the installation of the skills for coding agents that they name, reqman shall install the skills in the directories of the repository where those agents look for them.

A user who names none gets the skills for the agents of which the repository holds files, such as their settings, or, if it holds none, for every agent that reqman knows. For an agent that reqman does not know, the user names the directory. An update goes to the directories where the skills are already. So neither asks a question that a program could not answer.

*Rationale:* the agents read one format, but look for it in different directories ([the appendix on skills](../../sections/skills-for-coding-agents.md)). The project's developers know which agents they use, and a workflow of continuous integration that updates the skills has nobody to ask.
