---
version: 1
status: draft
title: Comparing parameter ranges
relationships:
  satisfy:
  - ADR-MODEL.PARAMETERS-02
  trace:
  - SDS-INTEROP.PROJECTFILE-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The core library compares as intervals the ranges that artifacts state of each parameter, and shows each range in the text that refers to it ([ADR-MODEL.PARAMETERS-02](../ADR/MODEL.PARAMETERS.md)).

**Steps:**

1. Read each range as an interval in the parameter's unit, each bound inclusive, exclusive or absent. Reject a range whose lower bound exceeds its upper bound, and a unit that UCUM does not define.
2. Disjoint ranges: for each parameter, sort the ranges of the artifacts that are not deprecated by their lower bounds, and pair each with the later ones whose lower bound lies above its upper bound, or equals it where either bound is exclusive. Each pair is a candidate conflict ([FRE-CONFLICT.RANGES-01](../FRE/CONFLICT.RANGES.md)).
3. Narrower ranges: from each artifact that states a range, follow the deriveReqt relationships upwards, breadth first, stopping on each path at the first artifact that states a range of the parameter. If the artifact's range is not within that ancestor's, the two are a candidate ([FRE-CONFLICT.NARROWER-01](../FRE/CONFLICT.NARROWER.md)).
4. Leave out each candidate that a dismissal names at both artifacts' current versions ([FDS-MODEL.OPENITEMS-02](MODEL.OPENITEMS.md)).
5. In display, replace each link to `param:NAME` with the artifact's range of the parameter and the symbol of its unit ([FRE-MODEL.PARAMTEXT-01](../FRE/MODEL.PARAMTEXT.md)).
