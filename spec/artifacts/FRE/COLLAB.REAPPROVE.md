---
version: 1
status: draft
title: Approvals lapse on change
relationships:
  deriveReqt:
  - HLR-COLLAB.REVIEW-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN the author of a change set changes its edits after a reviewer approved it, reqman shall withdraw that approval.

*Rationale:* an approval covers the edits that the reviewer read. The reference updates that reqman makes ([HLR-COLLAB.STALE-01](../HLR/COLLAB.STALE.md)) are not the author's, and do not withdraw it.
