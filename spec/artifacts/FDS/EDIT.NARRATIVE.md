---
version: 1
status: draft
title: Editing a section's text
relationships:
  satisfy:
  - ADR-EDIT.NARRATIVE-01
  trace:
  - FDS-EDIT.INPLACE-04
  - FDS-EDIT.ARRANGE-01
  - FDS-EDIT.KEEP-01
  - FDS-EDIT.VALIDATE-03
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman edits a section's text passage by passage, and its title in its heading ([ADR-EDIT.NARRATIVE-01](../ADR/EDIT.NARRATIVE.md)).

**Steps:**

1. Find the frame. In the lines of the section, read from input to input as the places of artifacts are ([FDS-EDIT.ARRANGE-01](EDIT.ARRANGE.md)), with the comments blanked at equal length, note the heading, with its command, its short title if it has one, its title and the label right after it; and the lines of each artifact, of each `\ input` and of each heading of a subsection. A passage is a run of lines between two of these that holds more than blanks and comments. The text of a chapter whose sections are in a file of its own starts in that file. A section that holds no passage has an empty one, right after its heading.
2. With a section's text, the service gives its title and its passages: for each, its file, its first and last lines, its LaTeX, its HTML and a stamp of its text. The reader shows each passage as it reads. Where the index allows edits ([FDS-ARCH.NOREPO-02](ARCH.NOREPO.md)), it shows a control that edits the passage, and one beside the title. The key that edits an artifact edits the section's first passage.
3. A passage is edited in the text editor of a body, with its bar ([FDS-EDIT.INSERT-01](EDIT.INSERT.md)), beside its preview, whose diagrams are drawn as a body's are ([FDS-EDIT.PREVIEW-01](EDIT.PREVIEW.md)). The title is edited in a field. The page keeps the draft as it keeps an artifact's ([FDS-EDIT.KEEP-01](EDIT.KEEP.md)), under the section's name and the passage's position among the section's, and lists it among the unsaved edits.
4. As the author types, the page sends the draft to be checked. The service puts it in place of the passage, in memory, imports the result, and runs the checks of the core library on it ([FDS-EDIT.VALIDATE-03](EDIT.VALIDATE.md)). It answers with the HTML, the drawings, the errors in the LaTeX, and the breaches that the edit brings in, each at its line.
5. Saving, the service compares the passage with the text from which the draft started, and writes the new lines in its place, and nothing else, as it writes an artifact ([FDS-EDIT.INPLACE-04](EDIT.INPLACE.md), step 8). The edit joins those that can be undone.
6. Saving a title, the service writes it in the heading's argument alone. The section's name follows its title: the answer gives the new name, and the page replaces its address with it, and moves the section's pins and unsaved edits to it.

The page checks and saves the edit of a section through the requests that check and save an artifact, whose draft then names the section and the passage. They take the same role.

**Refusals:** those of a body ([FDS-EDIT.INPLACE-04](EDIT.INPLACE.md)), but for verbatim text, which a passage may hold; in a passage, a heading of any level, an input, a requirement, or the start or the end of the document; in a title, what the title of an artifact refuses.

**Failures:** where the passage is no longer the text from which the draft started, the service refuses the edit, and the page shows the current text beside the author's. Text in an environment that an artifact stands in makes no passage: the reader shows it without a control, and says why.

**Invariants:** an unchanged draft writes nothing. An edit changes the lines of its passage, or the title in the heading, and nothing else. Undoing gives the bytes back. No edit of a section changes an artifact.
