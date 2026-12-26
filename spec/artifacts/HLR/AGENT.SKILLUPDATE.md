---
version: 1
status: draft
title: Installed skills updated
relationships:
  trace:
  - HLR-AGENT.SKILLS-01
coverage:
  refine:
  - UC-AGENT.SKILLS-01: Show a developer who has moved to a later release of reqman updating the skills, and reviewing what changed in them before committing it.
  deriveReqt:
  - FRE-AGENT.SKILLEDITED-01: Settle what an update does with a skill that the project has changed since its installation, so that neither the change nor the update is lost unseen.
  - FRE-AGENT.SKILLAGE-01: Tell a user that the installed skills come from another release of reqman than the one that they run, an earlier or a later one, since the developers of a project need not all run the same.
  satisfy:
  - ADR-AGENT.SKILLRECORD-01: "Decide how an update tells what reqman installed, and from which release, from what the project changed or wrote itself: a record beside the skills, a mark in each, or a comparison with the skills of the known releases."
---

WHEN a user requests the update of the skills that reqman installed in a repository, reqman shall bring them to the release of reqman that the user runs, without losing what the project has changed in them.

The skills of a release fit that release: its commands, its LaTeX and its rules.

*Rationale:* the stakeholder's request of 26 December 2026, for version 0.4 of reqman. A skill that stays behind when reqman changes tells an agent to run a command that is gone, or leaves out a rule that is now checked, and nobody sees why the agent errs. Skills copied into a repository do stay behind: in a study of public ones, two fifths of the copies that nobody had touched since had missed an update of their source. Projects had changed nearly half of all the copies, mostly to fit them to their own surroundings, and such changes must outlive an update ([the appendix on skills](../../sections/skills-for-coding-agents.md)).
