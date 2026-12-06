---
version: 1
status: draft
title: Suspect dependents
coverage:
  refine:
  - UC-IMPACT.REVIEW-02: "Show a user, human or agent, working through the dependents that a change made suspect: reading what changed, then recording that each still holds or revising it."
  deriveReqt:
  - FRE-IMPACT.MARK-02: Specify what a suspect mark records (the altered artifact, its versions before and after, and the change set that altered it), and settle that a dependent suspect for several alterations stays suspect until a review follows each.
  - FRE-IMPACT.REVIEWREC-01: "Specify what a review records: the reviewer, the time, and the verdict that the dependent holds or the change set that revises it."
  - FRE-CHECK.OPEN-01: List the suspect artifacts among the open items that the checks report.
---

WHEN a change set that alters an artifact is accepted, reqman shall mark every direct dependent of that artifact as suspect until a user records a review of the dependent.

A review records either that the dependent still holds, or the change set that revises it. A revision alters the dependent in turn, so its own dependents become suspect: a change travels down the refinement chain one reviewed step at a time. An agent's review of an accepted or implemented dependent waits for a human user's approval ([HLR-AGENT.REVIEW-01](AGENT.REVIEW.md)).
