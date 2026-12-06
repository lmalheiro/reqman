---
version: 1
status: draft
title: Parameters, units and ranges
relationships:
  verify:
  - FRE-MODEL.PARAMDECL-01
  - FRE-MODEL.PARAMTEXT-01
  - FDS-MODEL.RANGES-01
coverage:
  satisfy:
  - IMP
---

**Method:** API; crate tests of the core library.

**Steps:**

1. Declare the parameter `latency` in `ms`. Expect it declared. Declare it again, and declare a parameter in a unit that UCUM does not define. Expect each refused ([FRE-MODEL.PARAMDECL-01](../FRE/MODEL.PARAMDECL.md)).
2. State, in artifacts, a range with a lower bound alone, one with an upper bound alone, and one with both, with each bound inclusive in one case and exclusive in another. Expect each read as that interval ([FRE-MODEL.PARAMDECL-01](../FRE/MODEL.PARAMDECL.md), [FDS-MODEL.RANGES-01](../FDS/MODEL.RANGES.md)).
3. State a range whose lower bound exceeds its upper bound. Expect it rejected ([FDS-MODEL.RANGES-01](../FDS/MODEL.RANGES.md)).
4. Display an artifact whose body refers to `latency`. Expect, at the place of the reference, the artifact's range of the parameter and the symbol `ms` ([FRE-MODEL.PARAMTEXT-01](../FRE/MODEL.PARAMTEXT.md)).
