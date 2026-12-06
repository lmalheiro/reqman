---
version: 1
status: draft
title: Conflicting parameter ranges
coverage:
  deriveReqt:
  - FRE-CONFLICT.RANGES-01: Settle when ranges are compared (when the checks run, and when a change set that states a range is submitted), what the candidate shows (the parameter and both ranges), and that deprecated artifacts are left out.
---

IF two artifacts of a specification allow ranges of the same parameter that do not overlap, THEN reqman shall report the pair as a candidate conflict.

Parameters are those of [HLR-MODEL.PARAMETER-01](MODEL.PARAMETER.md).
