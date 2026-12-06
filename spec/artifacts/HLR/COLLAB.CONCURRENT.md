---
version: 1
status: draft
title: No lost concurrent edits
coverage:
  refine:
  - UC-COLLAB.SUBMIT-01: Show the author reconciling their change set with one accepted meanwhile that altered the same artifact.
  deriveReqt:
  - FRE-COLLAB.THREEWAY-01: "Specify what the user reconciles from: the artifact as each change set left it, and as it was before both."
  - FRE-COLLAB.PERARTIFACT-01: "Settle the unit of concurrency: change sets that alter different artifacts, or different narrative sections, are accepted without reconciliation."
---

IF a change set alters an artifact that another change set, accepted since the first was started, also altered, THEN reqman shall accept the first only after a user reconciles the two.
