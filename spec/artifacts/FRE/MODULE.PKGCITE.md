---
version: 1
status: draft
title: Citations checked by the build
relationships:
  deriveReqt:
  - HLR-MODULE.PACKAGE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF code that depends on the specification's package cites, in the form that the package provides, an artifact that the specification does not hold, THEN reqman shall make the build of that code fail.

*Rationale:* a citation that the build checks is corrected where it is written, before continuous integration runs.
