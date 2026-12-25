---
version: 1
status: draft
title: No section edit that breaks
relationships:
  deriveReqt:
  - HLR-EDIT.NARRATIVE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

IF an edit of a section's title or passage brings in a construct that would keep the specification from being read or published, or a line that frames the section, THEN reqman shall refuse to write the edit, naming the construct and its place.

A line that frames a section is a heading, an artifact or an input of another file ([FRE-EDIT.PASSAGE-01](EDIT.PASSAGE.md)). A section is added, and an artifact started, by other means.

*Rationale:* as for an artifact ([FRE-EDIT.BROKEN-01](EDIT.BROKEN.md)), an edit that breaks the document would stop every reader. One that frames the section anew would move artifacts and sections without the checks of a move.
