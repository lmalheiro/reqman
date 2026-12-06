---
version: 1
status: draft
title: Proposed revisions of dependents
coverage:
  refine:
  - UC-IMPACT.REVIEW-02: Show an agent proposing revisions of the suspect dependents, and a human user accepting or rejecting each.
  deriveReqt:
  - FRE-IMPACT.PROPOSE-01: Specify how a proposed revision is attached to a suspect artifact and shown with it, with the alteration it answers.
  - FRE-IMPACT.PROPOSED-01: Settle that accepting an attached revision records the review of the suspect artifact (HLR-IMPACT.SUSPECT-01).
---

WHILE an artifact is suspect, reqman shall let an agent attach to it a change set that revises the artifact in response to the change that made it suspect.

*Rationale:* this is where agents carry a change beyond what can be done mechanically: they draft the revision each dependent needs. The change set is then accepted or rejected as any other ([HLR-COLLAB.CHANGESET-01](COLLAB.CHANGESET.md), [HLR-AGENT.APPROVAL-01](AGENT.APPROVAL.md)).
