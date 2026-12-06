---
version: 1
status: draft
title: Propagation to copies
coverage:
  deriveReqt:
  - FRE-IMPACT.COPYVER-01: Settle that a copy that reqman alters takes its next version in the same change set, as its master does.
  - FRE-IMPACT.COPYLOCK-01: "Keep copies verbatim: an alteration of a copy without its master is refused."
---

WHEN a change set alters an artifact that other artifacts copy, reqman shall apply the same alteration to every copy, within that change set.
