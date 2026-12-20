---
version: 1
status: draft
title: Editing without markup
coverage:
  refine:
  - UC-EDIT.ARTIFACT-03: "Show an author adding an artifact, and altering another, in a client: setting their attributes, writing their bodies, relating them to other artifacts and declaring their coverage, without writing markup."
  - UC-EDIT.RELATE-01: Show an author adding an artifact and a relationship from the graph, where they see that the specification lacks them.
  deriveReqt:
  - FRE-EDIT.ATTRIBUTES-01: Specify how a human user sets identifier, type, stereotype, status and title, choosing type, stereotype and status among the values the project allows.
  - FRE-EDIT.LINKS-01: Specify how a human user adds and removes relationships and coverage obligations by choosing their kind and their target or type, and writing their note or reason.
  - FRE-EDIT.ONGRAPH-01: Let a human user add a relationship on the graph, by a line from one artifact to the other.
  - FRE-EDIT.STARTED-01: Settle what a new artifact starts with when it is started from another one, or from an obligation that nothing meets.
---

reqman shall let a human user set every attribute of an artifact other than its body, and every relationship and coverage obligation of the artifact, without writing markup.

Markup here is the syntax of a text representation, such as the macros of `reqman.sty`. How bodies are written is left to the requirements derived from [HLR-EDIT.RICH-01](EDIT.RICH.md).

*Rationale:* today an author writes LaTeX macros, and finds a mistake in them only when the document is built. A body is prose, which authors and agents write in the text format of the specification, a format that a decision will choose.
