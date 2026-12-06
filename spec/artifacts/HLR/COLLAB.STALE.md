---
version: 1
status: draft
title: Stale references at acceptance
coverage:
  deriveReqt:
  - FRE-IMPACT.REFSHOWN-01: Show the references updated at acceptance apart from the edits of the change set's author.
  - FRE-COLLAB.STALEGONE-01: "Settle the case of a reference to an artifact that a change set accepted meanwhile removed: acceptance waits until the reference goes."
---

IF a change set references an artifact under a version that a change set accepted since it was started has superseded, THEN reqman shall update the reference to the current version before accepting the change set.

*Rationale:* reference propagation ([HLR-IMPACT.REFERENCES-01](IMPACT.REFERENCES.md)) reaches only what the specification held when the new version was accepted; a change set prepared at the same time would otherwise bring the old identifier back.
