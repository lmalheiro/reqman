---
version: 1
status: draft
title: All edits or none
relationships:
  deriveReqt:
  - HLR-COLLAB.CHANGESET-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF one edit of a change set cannot be applied when the change set is accepted, THEN reqman shall apply none of the change set's edits, leaving it unaccepted.

*Rationale:* a change set applied in part would leave the specification in a state that nobody reviewed.
