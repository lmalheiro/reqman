---
version: 1
status: draft
title: Entries of the coverage report
relationships:
  deriveReqt:
  - HLR-CHECK.COVERAGE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman reports the coverage obligations that no artifact meets, reqman shall list each such obligation of an artifact that is not deprecated, with the artifact that declares it, the obligation's relationship kind, and the artifact type or the identifier of the artifact that it requires.

*Rationale:* a deprecated artifact is kept for its history only; the obligations it declared are gaps that nobody needs to close.
