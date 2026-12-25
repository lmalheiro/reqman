---
version: 1
status: draft
title: Inserting a diagram
relationships:
  verify:
  - FRE-EDIT.INSERTDIAGRAM-01
  - FDS-EDIT.INSERT-01
coverage:
  satisfy:
  - IMP
---

**Method:** automated tests of the page's texts and of the drawing; client.

**Setup:** a specification whose main file loads `reqman.sty`, `reqman-uml.sty` and `pgf-umlsd`, and another that does not load `pgf-umlsd`.

**Steps:**

1. Edit the body of an artifact. Insert each kind of diagram, once from the menu of diagrams and once by its key. Expect each at the cursor, on lines of its own, indented as the cursor's line, with its first name selected ([FRE-EDIT.INSERTDIAGRAM-01](../FRE/EDIT.INSERTDIAGRAM.md)).
2. Expect each preview drawn without an error: the local diagram with the artifacts around the one edited, the diagram of the domain with that artifact's domain, two classes with their fields and relationships, two packages, and three objects with an asynchronous message among their interactions ([FRE-EDIT.INSERTDIAGRAM-01](../FRE/EDIT.INSERTDIAGRAM.md)).
3. Undo once after an insertion. Expect the text as before it.
4. In the other specification, expect the sequence diagram disabled, naming `pgf-umlsd` ([FDS-EDIT.INSERT-01](../FDS/EDIT.INSERT.md)).
5. Edit a passage of a section that holds an artifact. Expect the same menu, with the local diagram of the section's first artifact ([FDS-EDIT.INSERT-01](../FDS/EDIT.INSERT.md)).
