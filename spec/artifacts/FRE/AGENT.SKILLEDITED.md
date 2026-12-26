---
version: 1
status: draft
title: Project's changes outlive updates
relationships:
  deriveReqt:
  - HLR-AGENT.SKILLUPDATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman updates a skill that the project has changed since its installation, reqman shall keep each line that the project has changed.

Where the new release says something else in the same lines, reqman names the file and the lines, with what the release says there.

*Rationale:* projects fit the skills that they copy to their own surroundings, and one study found nearly half of the copies changed ([the appendix on skills](../../sections/skills-for-coding-agents.md)). An update that took such changes away would not be requested twice, and one that passed over the file would leave the rest of it behind.
