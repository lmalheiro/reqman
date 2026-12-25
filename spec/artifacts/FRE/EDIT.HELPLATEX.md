---
version: 1
status: draft
title: LaTeX of each construct shown
relationships:
  deriveReqt:
  - HLR-EDIT.HELP-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

reqman's help shall document the LaTeX of each construct with which an author writes a specification, each with an example and with what that example gives.

The constructs are: the declaration of a type; an artifact, with its identifier, status, stereotype and title; each kind of relationship; obligations, and the terminal marker; references to an artifact, and to a figure or a table; emphasis, lists, tables and source code; formulas; and each kind of diagram that a body holds ([FRE-EDIT.DIAGRAM-01](EDIT.DIAGRAM.md)), those that the shortcuts insert among them ([FRE-EDIT.INSERTDIAGRAM-01](EDIT.INSERTDIAGRAM.md)). What an example gives is its text as the document reads it, or the picture that it draws.

*Rationale:* an author who knows what they want to say looks up how to write it. An example that draws is one that they can copy.
