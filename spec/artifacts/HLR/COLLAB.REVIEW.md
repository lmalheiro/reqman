---
version: 1
status: draft
title: Review before acceptance
coverage:
  refine:
  - UC-COLLAB.REVIEW-01: Show reviewers approving a change set, or asking for changes to it, until it has the approvals the project requires.
  deriveReqt:
  - FRE-COLLAB.VERDICT-01: "Specify the verdicts a reviewer can give: approval, a request for changes with its reasons, or rejection."
  - FRE-COLLAB.REAPPROVE-01: Settle that an approval lapses when the change set changes after it.
---

WHERE a project requires review, reqman shall accept a change set only after as many human users as the project sets have approved it, excluding its author and, for a change set an agent wrote, the human user on whose behalf the agent acted.
