---
version: 1
status: draft
title: Skills in one open format
relationships:
  satisfy:
  - HLR-AGENT.SKILLS-01
  - HLR-AGENT.SKILLAGENTS-01
  - FRE-AGENT.SKILLSET-01
  - FRE-AGENT.SKILLFILES-01
  - FRE-AGENT.SKILLRULES-01
  - FRE-AGENT.SKILLTARGET-01
  - FRE-AGENT.SKILLCLASH-01
  trace:
  - ADR-AGENT.PROTOCOL-01
  - ADR-INTEROP.FORMAT-03
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** reqman carries one text of each skill, in the open format Agent Skills, and installs it in the directories of the repository where the project's agents look: `.agents/skills`, `.claude/skills`, or both.

- The skills are a part of the reqman program, as the template of a new specification is, so that they fit the release that installs them, and need no network.
- A table in reqman says for each agent that it knows which of the two directories serves it. For another agent, the user names a directory.
- A command of the reqman program installs and updates them, and so does the menu of the project in the client of the workstation's user. The command asks nothing: what it is not told, it takes from the files that the repository holds of the agents ([FRE-AGENT.SKILLTARGET-01](../FRE/AGENT.SKILLTARGET.md)).
- The skills say how to go about a task, and have the agent run reqman's commands for the rest: the rules of the project, an artifact with its neighbourhood, the checks, and what follows from an edit ([ADR-AGENT.PROTOCOL-01](AGENT.PROTOCOL.md)). The agent writes the sources itself, with its own tools.
- Each skill also holds what an agent needs where reqman is not installed: the format of an artifact, and reqman's default rules.

**Context:** [HLR-AGENT.SKILLS-01](../HLR/AGENT.SKILLS.md) and [HLR-AGENT.SKILLAGENTS-01](../HLR/AGENT.SKILLAGENTS.md). The stakeholder has named two ways to serve any LLM: a standard that several share, or asking the target. [The appendix on skills](../../sections/skills-for-coding-agents.md) found the format in every agent that the stakeholder named, and two directories that together reach the nine agents that it looked at.

**Alternatives:**

- A form for each agent: more of what each can do, and in one trial more tasks solved, but as many texts to keep and to try as there are agents. reqman can make such forms from its one text later.
- A text that the target LLM writes for itself: it would reach agents that reqman does not know, but no release could be tried with it, an update could not tell the project's changes from the LLM's, and in one benchmark agents did worse with skills of their own than with none.
- Skills offered by reqman's MCP server: always those of the release that runs, but not in the repository, where the developers review them, and only for agents with a server set up.
- A link from one directory to the other in place of a second copy: nothing to keep in step, but Git checks a link out on Windows as a file that holds a path.
- The skills fetched from reqman's repository: new texts without a new release, but the network, and commands that the installed release lacks.

**Consequences:**

- reqman's commands have to read the LaTeX sources themselves ([FDS-INTEROP.READ-01](../FDS/INTEROP.READ.md)), since the agent has written those a moment ago.
- An agent that reads both directories finds each skill twice. It takes one of the two, or lists both, and they say the same.
- That an agent finds a skill does not show that its model follows it. Only a trial shows that, with the agents of [REQ-AGENT.SKILLAGENTS-01](../REQ/AGENT.SKILLAGENTS.md).
