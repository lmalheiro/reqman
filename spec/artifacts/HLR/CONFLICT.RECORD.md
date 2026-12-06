---
version: 1
status: draft
title: Open conflicts until resolved
coverage:
  refine:
  - UC-CONFLICT.SETTLE-02: Show a human user resolving a confirmed conflict, by a change set that removes it or by a decision that accepts it.
  deriveReqt:
  - FRE-CONFLICT.RESOLVE-01: "Specify what a resolution records: the human user, the time, and the change set that removes the conflict, or the decision that accepts it with its reasons."
  - FRE-CONFLICT.CLOSE-01: "Settle when a resolution that names a change set closes the conflict: when that change set is accepted, not before."
  - FRE-CHECK.OPEN-01: List the open conflicts among the open items that the checks report.
---

reqman shall keep each confirmed conflict between artifacts open until a human user records its resolution.

A conflict is confirmed when a human user declares it, or confirms a candidate ([HLR-CONFLICT.CANDIDATE-01](CONFLICT.CANDIDATE.md)); a conflict that an agent reports is a candidate. A resolution names the change set that removes the conflict, or the decision that accepts it and why.
