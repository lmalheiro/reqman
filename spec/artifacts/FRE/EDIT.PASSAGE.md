---
version: 1
status: draft
title: Passages of a section edited
relationships:
  deriveReqt:
  - HLR-EDIT.NARRATIVE-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHILE a client displays a narrative section, reqman shall let a human user who may edit the specification edit each passage of the section's text on its own.

A passage is what stands between two of the lines that frame the section: its heading, the artifacts and the subsections that it holds, and the inputs of other files. The text before the first artifact is a passage, and so is each run of paragraphs, lists, tables and figures between two artifacts, or after the last. A section without a text has an empty passage, which takes its first words. The artifacts are edited in their own forms ([FRE-EDIT.ATTRIBUTES-01](EDIT.ATTRIBUTES.md)), and the subsections as sections of their own.

*Rationale:* an author changes a paragraph more often than a whole section. Edited one at a time, a passage keeps the artifacts beside it out of the edit, and the edit as small as what it changes.
