---
version: 1
status: draft
title: Body previewed while edited
coverage:
  refine:
  - UC-EDIT.DIAGRAM-01: Show an author changing a diagram of a body, and seeing at each change what its readers will see.
  deriveReqt:
  - FRE-EDIT.BESIDE-01: "Settle where the diagram that the author works on shows: beside its source, drawn again as the source changes."
  - FRE-EDIT.DRAWSTOP-01: "Settle what shows while a diagram cannot be drawn: the reason, at the line of the source that it concerns, and the last picture that could be drawn."
  - FRE-EDIT.TOSOURCE-01: Lead the author from a part of the picture to the line of the source that draws it.
---

WHILE a human user edits the body of an artifact, reqman shall display the body as its readers will see it, its diagrams drawn.

*Rationale:* a body is written as text, and so are its diagrams ([FRE-EDIT.DIAGRAM-01](../FRE/EDIT.DIAGRAM.md)). From the source of a sequence diagram, nobody reads whether it shows what its author meant. With the predecessor, an author builds the whole document to see that.
