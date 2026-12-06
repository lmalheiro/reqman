---
version: 1
status: draft
title: When an obligation is met
relationships:
  deriveReqt:
  - HLR-MODEL.COVERAGE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall count a coverage obligation of an artifact as met when a relationship of the obligation's kind targets the artifact from a source that is not deprecated and that is, for an obligation with an artifact type, of that type, or, for an obligation that names an artifact, that artifact.

*Rationale:* a deprecated test case verifies nothing. Counted, it would hide a gap from the report of [HLR-CHECK.COVERAGE-01](../HLR/CHECK.COVERAGE.md).
