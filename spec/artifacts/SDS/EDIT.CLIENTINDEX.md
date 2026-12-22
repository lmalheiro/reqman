---
version: 3
status: draft
title: Editor and its project index
relationships:
  satisfy:
  - ADR-EDIT.EDITOR-02
  trace:
  - SDS-ARCH.CLIENT-01
  - FDS-ARCH.EVENTS-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A client edits an artifact in forms and an editor of its LaTeX body, and checks each edit against an index of the whole project that it holds ([ADR-EDIT.EDITOR-02](../ADR/EDIT.EDITOR.md)).

**Elements:**

- The project index: for each artifact of the project, its identifier, type, stereotype, status, title, relationships, obligations, terminal marker and parameter ranges, without its body; the project file; and, for each dependency, the identifiers, titles, types and statuses of its interface artifacts. The client loads the index when it opens a project, and applies to it the changes that each event of an accepted change set carries.
- The attribute form: type, stereotype and status chosen among the values that the project file allows, SUBID and title written as text.
- The link editor: relationships and obligations as rows, each with its kind chosen from a list, and its target chosen among the artifacts, types and terminal marker that the index offers.
- The body editor: CodeMirror, bound to the front end, with a source of completions that the index feeds, decorations that mark breaches in the text, and a preview that the core library renders, with its formulas set as MathML ([FDS-VIEW.FORMULA-01](../FDS/VIEW.FORMULA.md)), and the pictures that LaTeX draws of diagrams and of what the core library does not render ([FDS-VIEW.PICTURE-02](../FDS/VIEW.PICTURE.md)).
- The checker: the core library in a web worker, which holds a copy of the index.

**Invariants:** the index holds no body, so its size grows with the artifacts and relationships alone. The index that a client holds after applying the events equals the one it would load afresh at the same position of the log.
