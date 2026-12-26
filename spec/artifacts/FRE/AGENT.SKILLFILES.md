---
version: 1
status: draft
title: Files of the skills
relationships:
  deriveReqt:
  - HLR-AGENT.SKILLS-01
  trace:
  - FRE-CODE.CITEFILES-04
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman installs or updates its skills, reqman shall write no file but those of the skills, in the repository that holds the specification.

reqman commits none of them, and names each file that it has written. The scan for citations passes over them ([FRE-CODE.CITEFILES-04](CODE.CITEFILES.md)).

*Rationale:* the user reviews and commits the skills as any other change of the project. A skill in the user's own directories would reach their other projects, and none of the other developers.
