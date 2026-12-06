---
version: 1
status: draft
title: Changes as change sets
coverage:
  refine:
  - UC-COLLAB.SUBMIT-01: Show an author grouping edits into a change set, describing it and submitting it, and the change set accepted or rejected as a whole.
  deriveReqt:
  - FRE-COLLAB.ATOMIC-01: "Settle what accepting as a whole means when one edit cannot be applied: none is."
  - FRE-COLLAB.RECORD-01: "Specify what a change set records: its author, a description, and the times of its submission and of its acceptance or rejection."
---

reqman shall apply edits to a specification only through change sets, each accepted or rejected as a whole.

A project may accept change sets as soon as they are submitted; [HLR-COLLAB.REVIEW-01](COLLAB.REVIEW.md) and [HLR-AGENT.APPROVAL-01](AGENT.APPROVAL.md) say when one waits.

*Rationale:* the change set is the unit of versioning ([HLR-MODEL.VERSION-01](MODEL.VERSION.md)), of impact analysis ([HLR-IMPACT.ANALYSIS-01](IMPACT.ANALYSIS.md)) and of review, as a pull request is for code.
