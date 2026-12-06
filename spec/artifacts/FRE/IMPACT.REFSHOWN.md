---
version: 1
status: draft
title: Reference updates shown apart
relationships:
  deriveReqt:
  - HLR-IMPACT.REFERENCES-01
  - HLR-COLLAB.STALE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman shall show the reference updates that it makes in a change set, whether when an artifact takes a new version or when the change set is accepted, apart from the edits of the change set's author.

*Rationale:* reqman updates references at two moments: in the change set that gives an artifact a new version ([HLR-IMPACT.REFERENCES-01](../HLR/IMPACT.REFERENCES.md)), and, for a change set written against an earlier state of the specification, when it is accepted ([HLR-COLLAB.STALE-01](../HLR/COLLAB.STALE.md)). Either way, a reviewer reads the author's edits, and needs to tell them from reqman's updates.
