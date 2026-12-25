---
version: 1
status: draft
title: Editing a section's text
relationships:
  verify:
  - UC-EDIT.NARRATIVE-01
  - FRE-EDIT.PASSAGE-01
  - FRE-EDIT.RETITLE-01
  - FRE-EDIT.SECTIONLINES-01
  - FRE-EDIT.SECTIONVIEW-01
  - FRE-EDIT.SECTIONBREACH-01
  - FRE-EDIT.SECTIONBROKEN-01
  - FDS-EDIT.NARRATIVE-01
coverage:
  satisfy:
  - IMP
---

**Method:** automated tests of the editor's session over the whole of this specification, and of the page; client, in the desktop client.

**Setup:** a copy of this specification in a repository of its own, with a section that holds a paragraph, an artifact, a figure and a subsection; a shared editor with a reader and an author signed in.

**Steps:**

1. Open the section. Expect a control that edits the title, one at the paragraph and one at the figure, and none at the artifact or the subsection. Expect none for the reader, and none in a copy that lies in no repository ([FRE-EDIT.PASSAGE-01](../FRE/EDIT.PASSAGE.md)).
2. Edit the paragraph. Expect its LaTeX in the text editor, and the paragraph beside it as the document reads. Edit the figure. Expect its picture to follow the source ([FRE-EDIT.SECTIONVIEW-01](../FRE/EDIT.SECTIONVIEW.md)).
3. Add a reference to an artifact that the specification does not hold. Expect the breach at its line, naming the rule ([FRE-EDIT.SECTIONBREACH-01](../FRE/EDIT.SECTIONBREACH.md)). Write a heading, an input, the start of a requirement, and a brace left open, one after the other. Expect each refused, with its place ([FRE-EDIT.SECTIONBROKEN-01](../FRE/EDIT.SECTIONBROKEN.md)).
4. Mend the passage, and save. Expect the file to differ from its earlier text in the lines of the paragraph alone. For every passage of every section of the specification, expect a draft that changes nothing to write nothing, and a changed one to change its own lines alone ([FRE-EDIT.SECTIONLINES-01](../FRE/EDIT.SECTIONLINES.md)).
5. Change the section's title, and save. Expect the heading to hold the new title, with its label and every reference to the label as they were, and the outline, the reader and the pin of the section to show it ([FRE-EDIT.RETITLE-01](../FRE/EDIT.RETITLE.md)).
6. Undo both edits. Expect the files' earlier bytes. Leave an edit of a passage unsaved, and open another section. Expect the edit listed, and as it was left when opened again. Change the passage in the file, and save the edit. Expect it refused, with the current text beside the edit ([FDS-EDIT.NARRATIVE-01](../FDS/EDIT.NARRATIVE.md)).
