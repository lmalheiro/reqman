---
version: 1
status: draft
title: Parameters with UCUM units
relationships:
  satisfy:
  - FRE-MODEL.PARAMDECL-01
  - FRE-MODEL.PARAMTEXT-01
  - FRE-CONFLICT.RANGES-01
  - FRE-CONFLICT.NARROWER-01
  trace:
  - ADR-INTEROP.FORMAT-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:**

- The project file declares each parameter with its name, its unit, written in the Unified Code for Units of Measure (UCUM), and a description. An artifact states its range of a parameter in its front matter, in the parameter's unit: a lower bound, an upper bound or both, each inclusive or exclusive ([FRE-MODEL.PARAMDECL-01](../FRE/MODEL.PARAMDECL.md)).
- A body refers to a parameter with a link whose target is the parameter's name after the prefix `param:`. Wherever reqman displays the body, it shows at that place the range that the artifact allows ([FRE-MODEL.PARAMTEXT-01](../FRE/MODEL.PARAMTEXT.md)).
- The checks compare ranges as intervals. Two artifacts, neither of them deprecated, whose ranges of a parameter share no value, form a candidate conflict ([FRE-CONFLICT.RANGES-01](../FRE/CONFLICT.RANGES.md)). So does an artifact whose range is not within that of its nearest ancestor for the parameter: the first artifact, following deriveReqt relationships upwards, that states a range of it ([FRE-CONFLICT.NARROWER-01](../FRE/CONFLICT.NARROWER.md)).
- A candidate that a check detects is derived again at each check, and recorded only when a user confirms or dismisses it ([ADR-MODEL.RECORDS-01](MODEL.RECORDS.md)).

**Context:** [HLR-MODEL.PARAMETER-01](../HLR/MODEL.PARAMETER.md) states the quantities that an artifact constrains as parameters, so that reqman can find the conflicts of [HLR-CONFLICT.PARAMETER-01](../HLR/CONFLICT.PARAMETER.md) and [HLR-CONFLICT.DERIVED-01](../HLR/CONFLICT.DERIVED.md) mechanically.

**Alternatives:**

- Units written freely: simpler, but nothing would tell a misspelt unit from a real one.
- Values written in the prose and marked there: the prose stays as written, but prose and value can drift apart, which [FRE-MODEL.PARAMTEXT-01](../FRE/MODEL.PARAMTEXT.md) rules out.

**Consequences:** with one unit per parameter, comparing ranges needs no conversion, and the comparison of intervals is exact. UCUM gives each unit a meaning that reqman can check and display. A parameter is also what a constant of a formal model can be bound to ([the TLA+ appendix](../../sections/formal-verification-with-tla.md)).
