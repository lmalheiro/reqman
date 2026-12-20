---
version: 1
status: draft
title: Changing a diagram
relationships:
  verify:
  - UC-EDIT.DIAGRAM-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance; client, for the display; on a machine with LaTeX, and on one without it.

**Setup:** the sample project, with an artifact whose body holds a sequence diagram, a paragraph and a state machine diagram.

**Steps:**

1. Main flow, step 1: display the artifact. Expect both diagrams drawn in its text. Select the first, and expect it alone, and larger once zoomed.
2. Main flow, step 2: choose to edit it. Expect the artifact open for editing, the cursor in the first diagram's source, and the diagram beside the source.
3. Main flow, step 3: select a message in the picture. Expect the cursor at the line that draws it.
4. Main flow, step 4: change that line, then add a message. Expect the picture to hold the changed message, then the added one.
5. Main flow, step 5: misspell a macro. Expect LaTeX's message at its line, and the picture as before. Correct the line, and expect the message gone.
6. Main flow, step 6: save the edit. Expect the artifact displayed with the diagram as changed.
7. First alternative flow: move the cursor to the source of the second diagram, then to the paragraph. Expect the second diagram, then the graph.
8. Second alternative flow: carry out steps 2 and 6 on the machine without LaTeX. Expect each diagram's source in its place, the name of what is missing, and the edit saved.
