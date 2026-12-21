---
version: 1
status: draft
title: Going to an artifact
relationships:
  satisfy:
  - ADR-VIEW.WORKSPACE-01
  trace:
  - SDS-VIEW.WORKSPACE-04
  - FDS-VIEW.DRAW-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Whatever names an artifact on the page of a client leads to it, in the same way from everywhere ([ADR-VIEW.WORKSPACE-01](../ADR/VIEW.WORKSPACE.md)).

**Steps:**

1. The user selects an artifact: on the graph, in a list, at the end of a relationship, in a text or in the message of a breach; or goes to the next match of a search, or to the artifact before or after in the document.
2. If a form waits for an artifact, as the target of a relationship or of an obligation, the form takes it, and nothing else changes.
3. Otherwise the panel displays the artifact. If the graph does not show it, the graph turns to its domain, to what lies around it with the depth and the direction in use, or stays at the whole project ([FRE-VIEW.FOLLOW-01](../FRE/VIEW.FOLLOW.md)).
4. The page takes the address of the new view, and leaves the one before to the browser's history. When the browser goes back or forward, the page displays what the address says.
5. On the graph, an arrow key goes from the artifact that is open to the nearest one in that direction. To the left and to the right, where the relationships lead, an artifact that it is related to comes before the others.
6. A breach opens its artifact with the breach in view or, if the artifact is open for editing, with the field or the passage that the breach concerns. One of a section opens the section. One in a file of source code opens the file at its line, where the files lie on the user's machine.
7. A reference to a figure, a table or a section opens the text that holds it, with it in view.

**Failures:** where an address names an artifact that the specification does not hold, the panel says so, and the rest of the page works.
