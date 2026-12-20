---
version: 1
status: draft
title: Read a specification
relationships:
  refine:
  - HLR-VIEW.NAVIGATE-01
  - HLR-VIEW.READ-01
coverage:
  verify:
  - TC
---

A reader reads a part of a specification in the order of its document, and goes from there to what it rests on.

**Actors:** a reader, a human user; a colleague of theirs.

**Main flow:**

1. The reader opens a section in the outline of the document. reqman displays the text of the section, and the outline lists the artifacts that the section places.
2. The reader opens the first of these artifacts, reads it, and goes on to the one after it.
3. In its text, the reader meets a reference to a figure, which reads as the opening words of the figure's caption. They follow it. reqman displays the text that holds the figure, with the figure in view.
4. The reader selects a diagram. reqman shows it alone, and the reader zooms in on a part of it.
5. The reader goes back to the artifact, and selects one that it derives from. reqman displays that one, and shows it on the graph.
6. The reader sends a colleague the address of this view. The colleague opens it, and finds the same artifact beside the same graph.

**Alternative flows:**

- The reader reads on a phone. The client shows the outline, the graph or the text, one at a time, and what the reader selects comes to the front.
- The reader uses the keyboard alone. They search for an artifact, go to its neighbours on the graph with the arrow keys, and open the one that they reach.

**Outcome:** the reader has read the part in its authors' order, knows what it rests on, and can lead somebody else to the same place.
