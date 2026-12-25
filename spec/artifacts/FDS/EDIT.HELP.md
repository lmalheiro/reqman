---
version: 1
status: draft
title: Showing the help
relationships:
  satisfy:
  - ADR-EDIT.HELP-01
  trace:
  - FDS-VIEW.PICTURE-02
  - FDS-VIEW.RETURN-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman shows its help from the pages that its release carries ([ADR-EDIT.HELP-01](../ADR/EDIT.HELP.md)).

**Steps:**

1. The pages are Markdown files under `docs/help`, one for each subject, whose first line is the title: getting started, the clients, the model, artifacts and relationships, text, formulas and references, and diagrams. A block of code marked `latex` is an example. The editor's program takes them in when it is built, in their order, and gives their titles and the version of its release with the index.
2. The menu of help stands in the bar at the top, after the menu of the project, in every client and for every role. It lists the pages, then the keys, which opens the list of keys, and the name and version of the release. The key F1 opens the page read last, or else the first.
3. Choosing a page, the page asks the service for it. The service renders its Markdown as it renders a section's text. Beside the source of each example, it gives what the document makes of that: a text; an artifact, with its relationships and its obligations; a table of types; or a drawing. It answers any user that it admits, a reader included.
4. The examples stand in a specification of their own, which the service reads in memory: the sample ([FDS-EDIT.SAMPLE-01](EDIT.SAMPLE.md)), with a chapter for each example. So an example may name the artifacts of another. The names lead nowhere, since that specification is not the one on display.
5. The middle of the page shows the page of help in place of the graph, with the list of pages beside it, and in it the headings of the open one. A link to another page opens that one there. Close, or Esc, brings back the graph, and the focus to where it was. While the user chooses an artifact on the graph, the graph shows, and the help after it. A narrow window brings the middle to the front. The panel, and an edit in it, stay as they were.
6. The page asks for the drawing of each example as it asks for a body's ([FDS-VIEW.PICTURE-02](VIEW.PICTURE.md)), and says that the help holds it. The service draws the examples of the help alone, with the preamble of the template's main file, whatever specification is open. The page shows the picture beside the source and, enlarged, over the page of help, to which Esc leads back.
7. The page's address names the page of help, so that the browser's back and forward go through it ([FDS-VIEW.RETURN-01](VIEW.RETURN.md)).

**Failures:** without LaTeX, an example shows its source alone, and says why. A page that the release does not hold is not found, and the page says so.

**Invariants:** no request leaves the machine. The help is the same for every specification and every user. A test draws every example where LaTeX is installed, and builds a document that holds them all. Another finds in the page on the clients each entry of the list of keys and of the menus.
