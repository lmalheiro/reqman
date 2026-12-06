---
version: 1
status: draft
title: Withdrawing a share
relationships:
  deriveReqt:
  - HLR-TENANT.SHARE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN an account's administrators withdraw the share of a release, reqman shall refuse new dependencies on the release, while the projects that already depend on it keep it.

*Rationale:* removing the release from its dependents would break specifications that relied on it in good faith.
