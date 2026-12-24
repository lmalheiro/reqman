---
version: 1
status: draft
title: A stand-alone product
coverage:
  refine:
  - UC-ARCH.SETUP-01: Show a developer installing reqman on a machine that has nothing else for it, then reading, drawing and editing a specification from a clone of its repository.
  deriveReqt:
  - REQ-ARCH.ONEINSTALL-01: "The single install: for each system, one package that installs reqman with every program that reqman runs."
  - REQ-ARCH.NOTHINGELSE-01: All the LaTeX of a specification read, displayed and drawn with the files of reqman's installation and of the specification alone.
  - REQ-ARCH.GITREPO-01: "The Git repository that editing takes for granted: what reqman does with a specification that lies outside one."
  - REQ-ARCH.OWNWINDOW-01: "No web browser: the desktop client shows its views in a window of its own."
  - REQ-ARCH.OSLIST-01: "The versions: Debian 13, Ubuntu and Windows among the systems on which the desktop client runs."
  - REQ-AGENT.ANYAGENT-01: "The checks that need judgement: findings taken from whichever coding agent the user runs, and whichever model it runs."
  satisfy:
  - ADR-ARCH.INSTALL-01: Decide what the package of each system brings, and where reqman finds the programs that it runs.
  - ADR-ARCH.CLIENTS-01: The desktop client is the front end in a shell of its own, in the operating system's web view rather than a web browser.
---

reqman shall be a stand-alone product on each operating system for which it has a version, as listed below:

- it installs in a single step;
- it processes and displays all the LaTeX of a specification with no other software or LaTeX package to install: the specification's own LaTeX files are all that it needs;
- it takes the specification that a user edits to be in a Git repository;
- it needs no web browser to be used;
- it has versions for Debian 13, Ubuntu and Microsoft Windows.

The checks of an edited specification that need judgement, such as whether its statements adhere to EARS in their sense as well as in their form, may rely on a coding agent that the user installs apart: Claude Code, Codex, or an equivalent tool, including one that runs an open-weight model such as DeepSeek, Kimi or Qwen ([HLR-CHECK.FINDINGS-01](CHECK.FINDINGS.md)). The mechanical checks need no agent ([HLR-CHECK.QUALITY-01](CHECK.QUALITY.md)).

*Rationale:* the stakeholder's statement of 24 December 2026. Who installs reqman gets in that one step everything that it runs, and brings the specification alone. The coding agent is the user's own choice, and the models that agents run change faster than reqman's releases. The operating systems on which the desktop client runs in general, macOS among them, remain those of [HLR-ARCH.PLATFORMS-01](ARCH.PLATFORMS.md).
