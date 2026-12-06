---
version: 1
status: draft
title: Candidates from parameter ranges
relationships:
  verify:
  - FRE-CONFLICT.RANGES-01
  - FRE-CONFLICT.NARROWER-01
  - FDS-MODEL.RANGES-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library; API.

**Steps:**

1. Check ranges of one parameter: `[0, 50)` against `[50, 100]`, `(10, 20)` against `[30, 40]`, and `[0, 50]` against `[50, 100]`. Expect the first two pairs reported as candidates, with the parameter and both ranges, and the third not ([FRE-CONFLICT.RANGES-01](../FRE/CONFLICT.RANGES.md), [FDS-MODEL.RANGES-01](../FDS/MODEL.RANGES.md)).
2. Deprecate one artifact of the first pair. Expect the pair no longer reported ([FRE-CONFLICT.RANGES-01](../FRE/CONFLICT.RANGES.md)).
3. Submit a change set that states a range disjoint from another artifact's. Expect the candidate reported at submission ([FRE-CONFLICT.RANGES-01](../FRE/CONFLICT.RANGES.md)).
4. Let C derive from P, and G from C, with P allowing `[0, 100]`. Give G `[0, 120]` while C states no range. Expect G and P reported. Give C `[0, 200]`. Expect C and P reported, and G no longer, its nearest ancestor for the parameter being C ([FRE-CONFLICT.NARROWER-01](../FRE/CONFLICT.NARROWER.md), [FDS-MODEL.RANGES-01](../FDS/MODEL.RANGES.md)).
