---
version: 1
status: draft
title: Share skills through a repository
relationships:
  refine:
  - HLR-AGENT.SKILLS-01
  - HLR-AGENT.SKILLUPDATE-01
  - HLR-AGENT.SKILLAGENTS-01
coverage:
  verify:
  - TC
---

A developer installs reqman's skills in the repository of a project, where the coding agents of all its developers find them, and later updates them.

**Actors:** two developers of a project, human users, each with a coding agent of another maker, such as Claude Code and Codex.

**Main flow:**

1. The first developer requests the skills from reqman in their clone of the repository, and names the agents that the project uses.
2. reqman writes the skills where these agents look for them, and lists the files that it has written. The developer reviews them, commits them, and pushes the commit.
3. The second developer pulls it, and asks their agent to write the functional requirements of a high-level requirement. The agent finds the skill by itself, takes the project's types, roles and rules from reqman, reads the high-level requirement with its neighbourhood, writes the requirements into the sources, and removes what reqman's checks report.
4. The first developer asks their own agent to check the new requirements. It finds the same skills, and reports what needs judgement.
5. The first developer moves to a later release of reqman, which tells them that the skills come from the one before. They request the update.
6. reqman brings the skills to the release that runs, and lists the files that have changed. The developer reviews the changes, and commits them.

**Alternative flows:**

- At step 1, the developer names no agent. reqman takes those of which the repository holds files, or, if it holds none, all those that it knows.
- At step 1, the project uses an agent that reqman does not know. The developer names the directory in which it looks for skills.
- At step 3, the agent runs on a machine without reqman, as an agent in the cloud does. It follows the rules that the skill holds itself, reads the sources as they are, and says that reqman has not checked its text.
- At step 6, the project has changed a skill since its installation. reqman keeps the changes, and names the lines in which the new release says something else.
- After step 6, the second developer still runs the earlier release. reqman tells them that the skills come from a later one, and leaves them as they are.

**Outcome:** the agents of all the project's developers follow the same rules, those of the project, and an update takes nothing from it unseen.
