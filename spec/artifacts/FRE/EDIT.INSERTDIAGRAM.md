---
version: 1
status: draft
title: Diagrams inserted while editing
relationships:
  deriveReqt:
  - HLR-EDIT.RICH-01
coverage:
  satisfy:
  - ADR
  verify:
  - TC
---

WHILE a human user edits the body of an artifact in a client, reqman shall let that user insert at the cursor, with a single action, the LaTeX of a diagram of each of these kinds: a local diagram of requirements, the diagram of a domain, a class diagram, a package diagram and a sequence diagram.

A single action is a key, or a control of the form. What each insertion holds:

- the local diagram: the artifacts around the artifact that the user edits;
- the diagram of a domain: the domain of the artifact that the user edits, under a caption that names it;
- the class diagram: two classes, each with a public and a private field, and relationships between them;
- the package diagram: two packages, and a relationship between them;
- the sequence diagram: three objects, and interactions of several kinds between them, an asynchronous call among them.

Each insertion draws as it is, with the packages that the specification loads, and the user then changes it while the preview shows it ([HLR-EDIT.PREVIEW-01](../HLR/EDIT.PREVIEW.md)). Once a client edits the text of a section ([HLR-EDIT.NARRATIVE-01](../HLR/EDIT.NARRATIVE.md)), the same insertions are offered there.

*Rationale:* the stakeholder's request of 25 December 2026. A diagram's LaTeX takes the macros of several packages ([FRE-EDIT.DIAGRAM-01](EDIT.DIAGRAM.md)). An author who writes one today copies another, or looks the macros up in the packages, before a line of it draws.
