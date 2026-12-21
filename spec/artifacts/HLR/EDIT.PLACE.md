---
version: 1
status: draft
title: Place of an artifact chosen
coverage:
  refine:
  - UC-EDIT.ARRANGE-01: Show an author adding requirements to the chapters that they belong to, and moving one that stands in the wrong chapter.
  deriveReqt:
  - FRE-EDIT.PLACE-01: Settle which places an author can choose for a new artifact.
  - FRE-EDIT.NOPLACE-01: Settle what happens to a new artifact whose place nobody has chosen, and nothing suggests.
  - FRE-EDIT.INSECTION-01: Let an author start an artifact from the section that it belongs to, and settle what reqman then proposes.
  - FRE-EDIT.MOVE-01: "Settle what a move changes of an artifact: its place, and neither its text nor its version."
  - FRE-EDIT.INOUTLINE-01: Let an author move an artifact in the outline of the document.
---

reqman shall let a human user choose where an artifact stands in the document of its specification: in which narrative section, and between which artifacts of that section.

The user chooses the place of an artifact when they add it, and can choose another at any later time.

*Rationale:* the stakeholder could not find how to tell the editor in which section or chapter a new requirement goes, and asks to add requirements to the sections, and to move them from one to another, in the list on the left of the page. A specification is read as a document ([HLR-MODEL.NARRATIVE-01](MODEL.NARRATIVE.md)). Whoever looks for a requirement in the chapter where it belongs misses one that stands elsewhere.
