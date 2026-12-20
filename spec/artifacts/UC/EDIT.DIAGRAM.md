---
version: 1
status: draft
title: Change a diagram
relationships:
  refine:
  - HLR-EDIT.PREVIEW-01
  - HLR-EDIT.RICH-01
coverage:
  verify:
  - TC
---

An author changes a sequence diagram in the body of an artifact, and sees at each change what its readers will see.

**Actor:** an author, a human user.

**Main flow:**

1. The author displays the artifact, whose text shows the diagram drawn. They select the diagram. reqman shows it alone, and the author zooms in on the part that they mean to change.
2. The author chooses to edit it. reqman opens the artifact for editing with the cursor in the source of the diagram, and shows the diagram beside the source.
3. The author selects a message in the picture. reqman moves the cursor to the line of the source that draws the message.
4. The author changes that line and adds another. reqman draws the diagram again after each change.
5. The author misspells a macro. reqman says so at the line, and goes on showing the last picture. The author corrects the line, and the picture follows.
6. The author saves the edit. reqman displays the artifact with the diagram as changed.

**Alternative flows:**

- At step 2, the author moves the cursor to the source of another diagram of the body. reqman shows that one. They move it to a paragraph, and reqman shows the graph again.
- The machine lacks a program that drawing takes. reqman shows the source of each diagram in its place, and names what is missing. The author edits and saves the artifact as before.

**Outcome:** the diagram shows what the author meant, and they saw so without building the document.
