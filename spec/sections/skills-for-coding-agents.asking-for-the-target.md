---
title: Asking for the Target
---

Installers of skills learn in two ways which agents they install for, and a third is possible.

**From the user.** GitHub's `gh skill install` takes the agent as an option, and asks for it where the option is missing. So does OpenSpec, which installs in a repository the instructions with which agents write specifications. The user knows best. The installer still needs a table of agents and their directories, which ages between its releases.

**From the surroundings.** `npx skills` looks for the agents that are installed on the machine. Where an agent runs the command itself, an environment variable gives it away: Claude Code sets `AI_AGENT`, for one. Neither says what the project's other developers use. What the repository holds already, such as a directory `.claude`, tells more.

**From the LLM itself.** reqman could run the agent and ask it where it looks for skills, or have it rewrite the skills for itself. This would reach agents that reqman does not know. Four things speak against it as the usual way:

- The agent has to be installed and signed in where reqman runs, and each question costs a run of it.
- Its answer may differ from one run to the next, and reqman cannot check it without knowing already what it asked for.
- Each project would get a text of its own. An update could not tell what the project had changed in it from what the LLM had, and no test of a release of reqman would have covered it.
- What an agent writes for itself may be worse than nothing. In SkillsBench, a benchmark of 87 tasks, curated skills raised the share of tasks that Claude Code, Codex and Gemini CLI solved by 18 to 25 percentage points. Skills that the same agents had first written for themselves lowered it by 8 to 12. How well an agent rewrites a skill that it is given, no study found here has measured.

Where a form for each agent proves worth having, a program can make it instead of an LLM. SkCC, a research prototype, translates one source of a skill into the form that suits each of four agents, the same way each time. In its authors' trial, the share of tasks solved rose by 7 points on average, most of all with Claude Code and with Kimi's agent, by 12 and 14.
