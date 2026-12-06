---
version: 1
status: draft
title: Rejected references explained
relationships:
  deriveReqt:
  - HLR-MODULE.ENCAPSULATE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman rejects a change set for a reference to another project's artifact, reqman shall name the reference, the release of the other project on which the project depends, and whether the artifact lies outside that release's interface or is absent from the release.

*Rationale:* the two cases have different fixes: ask the other project to add the artifact to its interface, or depend on another release.
