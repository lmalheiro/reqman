---
version: 1
status: draft
title: Impact of a change set
coverage:
  refine:
  - UC-IMPACT.ASSESS-01: Show a user assessing what a change set reaches, in the specification and in the code, before submitting or approving it.
  deriveReqt:
  - FRE-IMPACT.PENDING-01: Settle that the impact can be requested of a change set still being written or reviewed, not only of an accepted one.
  - FRE-IMPACT.REMOVAL-02: Settle that removing or deprecating an artifact reaches its dependents as an alteration does.
---

WHEN a user requests the impact of a change set, reqman shall list every artifact that depends on an artifact the change set alters, directly or through other dependents up to the depth the user requests, each with a shortest chain of relationships through which the change reaches it.
