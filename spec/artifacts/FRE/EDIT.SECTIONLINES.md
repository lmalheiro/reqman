---
version: 1
status: draft
title: Section edit keeps the rest
relationships:
  deriveReqt:
  - HLR-EDIT.NARRATIVE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN reqman writes an edit of a section's title or of one of its passages to the specification's files, reqman shall change in those files only the lines of that title or passage.

As for an artifact ([FRE-EDIT.INPLACE-01](EDIT.INPLACE.md)), an edit that changes nothing writes nothing, and the lines of the section's artifacts, of its comments and of its other passages keep their bytes.

*Rationale:* the author reviews the change in Git. A change beyond the lines that they edited would mix their edit with something that they did not ask for.
