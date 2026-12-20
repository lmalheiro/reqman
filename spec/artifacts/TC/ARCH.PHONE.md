---
version: 1
status: draft
title: The web client on a phone
relationships:
  verify:
  - REQ-ARCH.NARROW-01
  - REQ-ARCH.TOUCH-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, with the web client in a window of a phone's size that reports a touch screen and no pointer that hovers; on a phone, for the last step.

**Steps:**

1. In a window 320 CSS pixels wide, open each thing that the web client can display: the outline, the changes, the breaches, the graph, its table, an artifact, a section, the form of an edit, a diagram shown large, each menu and each question. Expect the page never wider than the window, and no control cut off or covered by another ([REQ-ARCH.NARROW-01](../REQ/ARCH.NARROW.md)).
2. With taps and drags of a finger alone, carry out each operation that the web client offers with a pointer and a keyboard: search, filter, open, centre the graph, show more neighbours, zoom, add, edit, relate, delete, undo. Expect each to succeed ([REQ-ARCH.TOUCH-01](../REQ/ARCH.TOUCH.md)).
3. Zoom the graph and a diagram with two fingers. Expect the point between them to stay under them ([REQ-ARCH.TOUCH-01](../REQ/ARCH.TOUCH.md)).
4. On a phone, carry out the main flow of [UC-EDIT.DIAGRAM-01](../UC/EDIT.DIAGRAM.md). Expect its outcome.
