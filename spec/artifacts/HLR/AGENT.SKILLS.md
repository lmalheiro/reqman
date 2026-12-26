---
version: 1
status: draft
title: Skills installed in a repository
relationships:
  trace:
  - HLR-AGENT.GUIDANCE-01
coverage:
  refine:
  - UC-AGENT.SKILLS-01: Show a developer installing the skills in a project's repository and committing them, and the coding agent of another developer writing and checking an artifact with them after a pull.
  deriveReqt:
  - FRE-AGENT.SKILLSET-01: "List the skills and what each lets an agent do: read an artifact with its neighbourhood, write one, edit one with all that follows from the edit, and check one, so that together they cover today's req-writing, req-checking and reqman-context."
  - FRE-AGENT.SKILLFILES-01: "Settle what an installation writes: files of the repository alone, which the user reviews and commits as any other change, and which the scan for citations passes over, as it does those in .claude (FRE-CODE.CITEFILES-03)."
  - FRE-AGENT.SKILLRULES-01: "Settle where the skills take the types, the relationship roles and the writing rules from: those that the project has adopted (HLR-AGENT.GUIDANCE-01), not reqman's defaults."
  satisfy:
  - ADR-AGENT.SKILLS-01: Decide how the skills come with a release of reqman, and what they rely on in the repository and on the machine where the agent runs.
---

WHEN a user requests reqman's skills for coding agents, reqman shall install, in the repository that holds the specification, the skills with which a coding agent writes, edits and checks the specification's artifacts.

The skills belong to that repository: once committed, they reach whoever clones it, and nothing changes in the user's other projects. They start from the `req-writing`, `req-checking` and `reqman-context` skills that reqman's own repository holds today ([Predecessor Toolchain](../../sections/system-context.predecessor-toolchain.md)).

*Rationale:* the stakeholder's request of 26 December 2026, for version 0.4 of reqman. An agent that has not been told a project's model, its LaTeX and its rules guesses them. Today a user has to copy the three skills from reqman's own repository, which whoever installs reqman as a stand-alone product never sees ([HLR-ARCH.STANDALONE-01](ARCH.STANDALONE.md)). Kept in the project's repository, the skills are reviewed and versioned with the specification, and the agents of all its developers follow the same ones.
