---
version: 1
status: draft
title: Reading in document order
coverage:
  refine:
  - UC-VIEW.READ-01: Show a reader reading a section of a specification and its artifacts, its diagrams and figures included.
  deriveReqt:
  - FRE-VIEW.OUTLINE-01: "Show the order of the document: the outline of its sections, each with its artifacts."
  - FRE-VIEW.PICTURES-01: "Settle how a diagram shows in a text that is read: drawn, in its place."
  - FRE-VIEW.FORMULA-01: "Settle how a formula shows in a text that is read: set as the PDF sets it, in its place."
  - FRE-VIEW.LARGE-01: Let the reader see a diagram larger than the column of its text allows.
  - FRE-VIEW.REFNAMES-01: Settle how a reference to a figure, a table or a section reads where it has no number.
---

reqman shall let a human user read a project's specification in a client in the order of its document, section by section, each with its text and its artifacts.

*Rationale:* the graph shows what depends on what. The order of the document is its authors' account of it: the text of a section introduces the artifacts that it places ([HLR-MODEL.NARRATIVE-01](MODEL.NARRATIVE.md)). A reader who is new to a specification starts there, and should need no published document to do so.
