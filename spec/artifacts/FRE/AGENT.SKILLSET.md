---
version: 1
status: draft
title: Skills that reqman installs
relationships:
  deriveReqt:
  - HLR-AGENT.SKILLS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a user requests reqman's skills for a repository, reqman shall install there one skill for each of these tasks of a coding agent:

- to read an artifact with its neighbourhood, and to find one;
- to write an artifact, with its relationships and its coverage obligations;
- to edit an artifact, with all that follows from the edit: its next version, the references to it, and the artifacts that no longer hold;
- to check artifacts, by the checks of reqman and by those that need the judgement of the agent.

*Rationale:* an agent loads a skill when a task calls for it, so each skill holds what one task needs. Together they cover the `reqman-context`, `req-writing` and `req-checking` skills of the predecessor, which leave the edit of an artifact to a part of the second.
