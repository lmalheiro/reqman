---
version: 1
status: draft
title: Drawing at the cursor
relationships:
  satisfy:
  - ADR-EDIT.PREVIEW-01
  trace:
  - FDS-EDIT.VALIDATE-03
  - FDS-VIEW.PICTURE-03
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The form of an artifact shows the diagram that the cursor is in, beside its source ([ADR-EDIT.PREVIEW-01](../ADR/EDIT.PREVIEW.md)).

**Steps:**

1. Each check of the edit ([FDS-EDIT.VALIDATE-03](EDIT.VALIDATE.md)) also yields the diagrams of the body: the source of each, without its comments, and the line of the body where it starts.
2. When the cursor enters the lines of a diagram, the client asks for its picture ([FDS-VIEW.PICTURE-03](VIEW.PICTURE.md)) and shows it in the place of the graph. It asks again when the source has changed. It asks for up to three pictures at a time, and for one place in the text only for the latest source, so that what an author types quickly never queues up.
3. The texts of the picture that come from the cursor's line are outlined. Where the line draws no text, those of the statement that the line belongs to are.
4. Selecting a text of the picture moves the cursor to the line that it comes from.
5. When the cursor leaves the diagram, or the author closes the picture, the graph takes its place again. A picture that the author closed stays closed until they ask for one.

**Reading:** a text that is read holds each diagram as its source. The client puts the picture in its stead once it has it. Selecting the picture shows it alone, with a control that opens the form with the cursor at the diagram's source. A reference to a label carries the label and the place of what it names, so that the client can display that.

**Failures:** while LaTeX stops at the source, or the body cannot be read, the last picture stays, faded, and the message stands under it and at its line in the text. Where the machine cannot draw at all, the client shows the source and why, and asks for no other diagram until the specification changes.
