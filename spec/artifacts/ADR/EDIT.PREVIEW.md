---
version: 1
status: draft
title: Diagram at the cursor drawn
relationships:
  satisfy:
  - FRE-EDIT.BESIDE-01
  - FRE-EDIT.DRAWSTOP-01
  - FRE-EDIT.TOSOURCE-01
  - FRE-VIEW.PICTURES-01
  - FRE-VIEW.REFNAMES-01
  trace:
  - ADR-EDIT.EDITOR-02
  - ADR-INTEROP.FORMAT-02
coverage:
  satisfy:
  - FDS
---

**Decision:** while an author edits a body, the client draws the diagram that their cursor is in, again after each change.

- The picture is the one that LaTeX draws ([ADR-INTEROP.FORMAT-02](INTEROP.FORMAT.md)), so the author sees what the document will hold. It takes the place of the graph, and gives it back once the cursor leaves the diagram ([FRE-EDIT.BESIDE-01](../FRE/EDIT.BESIDE.md)).
- While LaTeX cannot draw the source, the last picture stays, shown as out of date, and LaTeX's message stands at the line where it stopped ([FRE-EDIT.DRAWSTOP-01](../FRE/EDIT.DRAWSTOP.md)).
- LaTeX tells of each text in the picture which line of the source it comes from. Selecting the text moves the cursor to that line, and the cursor's line has its texts in the picture outlined ([FRE-EDIT.TOSOURCE-01](../FRE/EDIT.TOSOURCE.md)).
- Where a body or a section is read, the same pictures stand at their places in the text ([FRE-VIEW.PICTURES-01](../FRE/VIEW.PICTURES.md)), and a reference to a figure, a table or a section shows the opening words of its caption or title ([FRE-VIEW.REFNAMES-01](../FRE/VIEW.REFNAMES.md)).

**Context:** [HLR-EDIT.PREVIEW-01](../HLR/EDIT.PREVIEW.md) and [HLR-VIEW.READ-01](../HLR/VIEW.READ.md). A body is LaTeX, and most diagrams in it are sequence diagrams, whose source does not look like what it draws.

**Alternatives:**

- A button that previews a diagram: simple, but one more step after each change, which is when the author needs the picture.
- The page of the PDF beside the text, as editors for LaTeX show it: exact in everything, but it takes a run over the whole document at each change, and the author looks for the diagram on the page.
- Diagrams drawn in the page by a JavaScript library: at once, and without LaTeX, but not as the document shows them, or from a source that is not LaTeX.

**Consequences:** the service runs LaTeX on what an author types, which [REQ-INTEROP.SANDBOX-01](../REQ/INTEROP.SANDBOX.md) confines. A diagram that was drawn before shows at once, and a changed one takes a run of LaTeX. Where the service's machine has no LaTeX, the client shows the source of each diagram.
