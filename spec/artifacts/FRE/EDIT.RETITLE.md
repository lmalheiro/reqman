---
version: 1
status: draft
title: Section retitled
relationships:
  deriveReqt:
  - HLR-EDIT.NARRATIVE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHEN a human user saves a narrative section's title that they changed, reqman shall write the new title in the section's heading.

The section keeps its place in the document and its label, so that each reference to it still leads to it. The outline and the reader show the new title.

*Rationale:* the title is what a reader sees first of a section, in the document's contents and in the outline. It changes with the text that it names.
