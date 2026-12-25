---
version: 1
status: draft
title: Diagrams inserted from the form
relationships:
  satisfy:
  - FRE-EDIT.INSERTDIAGRAM-01
  trace:
  - ADR-EDIT.EDITOR-02
  - ADR-EDIT.PREVIEW-01
coverage:
  satisfy:
  - FDS
---

**Decision:** the bar of the text editor of a body holds a menu of diagrams, whose entries insert at the cursor the LaTeX of a diagram of each kind, each entry with a key of its own ([FRE-EDIT.INSERTDIAGRAM-01](../FRE/EDIT.INSERTDIAGRAM.md)).

- The page holds the five texts, in the LaTeX of the packages that reqman carries: `reqman.sty` for the local diagram and the diagram of a domain, `reqman-uml.sty` for the class and the package diagram, `pgf-umlsd` for the sequence diagram. It fills the local diagram with the artifact being edited, and the diagram of a domain with its domain.
- An insertion is one change of the text, which one undo of the text editor takes back. It stands on lines of its own, indented as the line of the cursor.
- An entry whose package the main file does not load is offered disabled, and names the package.
- The editor draws the local diagram as it draws the diagram of a domain: its copy of the post-processor lays it out from what the editor holds ([FDS-VIEW.DOCDOMAIN-01](../FDS/VIEW.DOCDOMAIN.md)), so that each insertion draws as it is.
- The text editor of a passage of a section has the same bar ([ADR-EDIT.NARRATIVE-01](EDIT.NARRATIVE.md)).

**Context:** [FRE-EDIT.INSERTDIAGRAM-01](../FRE/EDIT.INSERTDIAGRAM.md). A body is written in CodeMirror, beside a preview that draws its diagrams ([ADR-EDIT.EDITOR-02](EDIT.EDITOR.md), [ADR-EDIT.PREVIEW-01](EDIT.PREVIEW.md)). Until this decision, the editor showed a local diagram as code.

**Alternatives:**

- Texts kept in the specification, which its author edits: a project's own, but a specification would need them before its first diagram.
- Texts offered by completion, as references are: no new control, but a word that the author must know to type.
- A dialog that asks for the names first: fewer changes after, but more than a single action.
- A palette of shapes, placed with the pointer: closer to a drawing program, but a second way to write diagrams, to keep in step with their LaTeX.

**Consequences:** the texts follow the packages of the release. A specification with macros of its own writes them in its own way. A local diagram in a body takes Python, Jinja2 and Graphviz to draw, as the diagram of a domain does; without them it stays as code.
