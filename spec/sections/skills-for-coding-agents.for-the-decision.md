---
title: For the Decision
---

- The open format can carry the skills to all the agents of the table from one source, through `.agents/skills`, through `.claude/skills`, or through both, as the agents of the project need.
- With the format, there is one thing left to ask, which agents the project uses, and one time to ask it, the installation: an update finds the skills where they are. The user can answer, with what the repository holds as the suggestion, or by an option of the command where nobody is there to ask.
- For an agent that reqman does not know, the user can name the directory. Asking the LLM is best kept for this case: reqman gives the agent the skills as text, and the agent puts them where it finds them.
- If the skills come with reqman's installation, as GitLab's comes with its program, they fit the release and need no network. A record of what was installed then lets an update tell the project's own changes.
- The Model Context Protocol has an extension, final since September 2026, through which a server offers skills. Claude Code and OpenCode take them from there already. reqman's server could offer its own, always those of the release that runs. The repository would hold none of them, though, so this can add to installed skills, and not replace them.
- That an agent finds a skill does not show that it takes it up when a task calls for it, nor that its model then follows it. This takes a trial with each agent that reqman lists (REQ-AGENT.SKILLAGENTS-01), on the same artifacts to write, edit and check.
