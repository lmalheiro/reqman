---
version: 1
status: draft
title: Reading a specification
relationships:
  verify:
  - UC-VIEW.READ-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance; client, for the display.

**Setup:** the sample project, with a section that has a text of its own and two artifacts, the first of which refers to a figure in another section.

**Steps:**

1. Main flow, steps 1 and 2: open the section in the outline. Expect its text, and its two artifacts listed under it. Open the first, then go on to the next. Expect each displayed in turn.
2. Main flow, step 3: in the first artifact, follow the reference to the figure. Expect it to read as the caption's opening words, and the section that holds the figure displayed with the figure in view.
3. Main flow, step 4: select the figure's diagram. Expect it alone, and zoomed at request.
4. Main flow, step 5: go back to the artifact, and select one that it derives from. Expect that one displayed, and shown on the graph.
5. Main flow, step 6: open the address of the view in another client. Expect the same artifact beside the same graph.
6. First alternative flow: carry out steps 1 to 4 in a window 320 pixels wide. Expect one part of the page at a time, and each selection to bring the part that it concerns to the front.
7. Second alternative flow: with the keyboard alone, search for the first artifact, go from it to a neighbour on the graph, and open the neighbour. Expect it displayed.
