---
version: 1
status: draft
title: Skills of others kept
relationships:
  deriveReqt:
  - HLR-AGENT.SKILLS-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF a skill of the same name that reqman did not install lies where reqman would install one, THEN reqman shall leave that skill as it is, naming its directory.

reqman installs its other skills all the same.

*Rationale:* a project may have written a skill of its own, or have taken it from elsewhere, and nobody has asked reqman to replace it.
