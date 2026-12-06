---
version: 1
status: draft
title: Candidate conflicts
coverage:
  refine:
  - UC-CONFLICT.SETTLE-02: Show a candidate conflict, reported by a user or found by reqman, being confirmed or dismissed by a human user.
  deriveReqt:
  - FRE-CONFLICT.REPORTED-01: "Specify what a candidate records: the two artifacts and their versions, the user or the check that reported it, and the reason given."
  - FRE-CONFLICT.DISMISS-01: Settle that a dismissed candidate is not reported again while neither of its artifacts takes a new version.
  - FRE-CHECK.OPEN-01: List the unconfirmed candidate conflicts among the open items that the checks report.
---

reqman shall keep each candidate conflict between artifacts, whether a user reported it or reqman detected it, unconfirmed until a human user confirms or dismisses it.
