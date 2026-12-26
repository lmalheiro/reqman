---
version: 1
status: draft
title: Release of the installed skills
relationships:
  deriveReqt:
  - HLR-AGENT.SKILLUPDATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHILE the skills in a repository come from another release of reqman than the one that runs, reqman shall show its user that release, with the release that runs.

An earlier release leaves the skills of a later one as they are, also when an update is requested.

*Rationale:* the developers of a project need not all run the same release. One whose reqman is newer learns that an update is due. One whose reqman is older learns why their agent runs a command that is not there, and does not take the others back to the texts of their own release.
