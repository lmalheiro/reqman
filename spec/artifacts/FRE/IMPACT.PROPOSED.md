---
version: 1
status: draft
title: Accepted revision is the review
relationships:
  deriveReqt:
  - HLR-IMPACT.PROPOSAL-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a change set attached to a suspect artifact is accepted, reqman shall record a review of the artifact that revises it with that change set.

*Rationale:* the revision was the agent's answer to the alteration, and its acceptance the reviewers' verdict on it. Asking for a review of its own afterwards would make the same decision twice.
