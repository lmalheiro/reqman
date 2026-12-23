---
version: 1
status: draft
title: Artifact renamed in its form
relationships:
  deriveReqt:
  - HLR-EDIT.RENAME-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user saves the form of an artifact with another type or SUBID, reqman shall write the artifact under that type and SUBID.

*Rationale:* the type and the SUBID stand in the form beside the title, and an author changes them as they change the title. Without this, an author adds an artifact under the new name, deprecates the old one, and moves each reference by hand.
