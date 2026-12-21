---
version: 1
status: draft
title: Place chosen for a new artifact
relationships:
  deriveReqt:
  - HLR-EDIT.PLACE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user adds an artifact, reqman shall place it where the user chose: at the end of the text of any narrative section of the document, or right before or right after another artifact.

The text of a section, here, is what stands between its title and its first subsection. It may be empty, as in a chapter that holds sections alone.

*Rationale:* an author knows the chapters of a document by their names. One that is missing from the choice has them search for the reason instead of writing.
