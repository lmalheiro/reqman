---
version: 1
status: draft
title: Provenance of repository changes
relationships:
  deriveReqt:
  - HLR-AGENT.PROVENANCE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a change made in the repository merges, reqman shall take the provenance of its change set from the authors of its commits and from the agents that the commits name as co-authors.

*Rationale:* agents that work in a repository name themselves so in the commits they make, as the commits of reqman's own repository do.
