---
title: Where the Agents Look
---

[The table of directories](skills-for-coding-agents.where-the-agents-look.md) gives, for nine agents, the directories of a repository in which each looks for skills, according to its documentation.

| Agent | Directories in a repository |
| --- | --- |
| Claude Code | `.claude/skills` |
| Codex | `.agents/skills` |
| GitHub Copilot | `.agents/skills`, `.claude/skills`, `.github/skills` |
| Cursor | `.agents/skills`, `.cursor/skills`; for compatibility, `.claude/skills` and `.codex/skills` |
| Gemini CLI | `.agents/skills`, `.gemini/skills` |
| OpenCode | `.opencode/skills`; for compatibility, `.agents/skills` and `.claude/skills` |
| Deep Code, for DeepSeek | `.agents/skills`, `.deepcode/skills` |
| Kimi Code CLI | `.agents/skills`, `.kimi-code/skills` |
| Qwen Code | `.agents/skills`, `.qwen/skills` |

*Table: Where coding agents look for skills.*

Two directories thus reach all nine. `.agents/skills` alone serves each of them but Claude Code, and `.claude/skills` alone serves Claude Code, Copilot, Cursor and OpenCode. The convention does not hold everywhere: of the 78 agents that the installer `npx skills` knows, it puts the skills of 57 into `.agents/skills`, and those of the others into directories of their own.

The agents differ in more than the directory:

- **A skill in both directories.** An agent that reads both finds it twice: OpenCode takes one of the two, and Copilot in VS Code lists both. A link from one directory to the other saves the second copy, and Claude Code follows it, but Git on Windows checks a link out as a small text file unless it is set up otherwise.
- **The choice of a skill.** Since its version 0.176, the command line of Codex by default tells its model the names of the skills without their descriptions. A name must then say by itself what the skill is for.
- **Additions.** Claude Code and others have added fields and placeholders of their own. A skill for all of them keeps to the six fields of the format.
- **The call.** A user calls a skill as `/name` in Claude Code, with a dollar sign in place of the slash in Codex, and as `/skill:name` in Kimi Code CLI. A skill that sends the agent on to another one gives its name alone.
