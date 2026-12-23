---
version: 1
status: draft
title: References follow a rename
relationships:
  deriveReqt:
  - HLR-EDIT.RENAME-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman writes an artifact under another type or SUBID, reqman shall give each reference to the artifact in the specification the artifact's new identifier, in the same edit.

*Rationale:* a reference that keeps the earlier key names an artifact that the document no longer shows. By hand, an author misses the references in files that they do not have open.
