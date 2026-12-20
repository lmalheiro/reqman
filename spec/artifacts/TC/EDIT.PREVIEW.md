---
version: 1
status: draft
title: Diagrams beside their source
relationships:
  verify:
  - FRE-EDIT.BESIDE-01
  - FRE-EDIT.DRAWSTOP-01
  - FRE-EDIT.TOSOURCE-01
  - FRE-VIEW.PICTURES-01
  - FRE-VIEW.REFNAMES-01
  - FDS-EDIT.PREVIEW-01
coverage:
  satisfy:
  - IMP
---

**Method:** client; crate tests of the front end, and of the program that draws.

**Steps:**

1. In the form of an artifact whose body holds two diagrams, move the cursor through each line of the body. Expect the diagram whose source holds the line beside the text, and the graph where none does ([FRE-EDIT.BESIDE-01](../FRE/EDIT.BESIDE.md)).
2. Change the source ten times in quick succession while a picture is being drawn. Expect the picture that shows at the end to be that of the last source ([FDS-EDIT.PREVIEW-01](../FDS/EDIT.PREVIEW.md)).
3. Break the source on its third line, in turn with a macro that nothing defines and with an open brace. Expect each time a message at the line, and the last picture still there ([FRE-EDIT.DRAWSTOP-01](../FRE/EDIT.DRAWSTOP.md)).
4. For each text of the pictures of this specification's diagrams, select it. Expect the cursor at the line that writes it ([FRE-EDIT.TOSOURCE-01](../FRE/EDIT.TOSOURCE.md)). Move the cursor to a line that draws no text, such as the options of a node. Expect the texts of its statement outlined ([FDS-EDIT.PREVIEW-01](../FDS/EDIT.PREVIEW.md)).
5. Display an artifact and a section that hold diagrams. Expect each drawn, at its place in the text ([FRE-VIEW.PICTURES-01](../FRE/VIEW.PICTURES.md)).
6. Display a text that refers to a figure, a table, a section and an artifact by their labels. Expect each reference to read as the opening words of the caption or the title, and to lead to what it names ([FRE-VIEW.REFNAMES-01](../FRE/VIEW.REFNAMES.md)).
