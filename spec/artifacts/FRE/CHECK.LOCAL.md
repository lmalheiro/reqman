---
version: 1
status: draft
title: Same check on a workstation
relationships:
  deriveReqt:
  - HLR-CHECK.CI-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall let a developer or an agent run on a workstation the check that continuous integration runs, with the same result for the same change.

*Rationale:* an agent can then check its change before it opens a pull request, and spend no run of continuous integration on a breach that it could have seen.
