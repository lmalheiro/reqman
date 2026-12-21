---
version: 1
status: draft
title: Putting artifacts in their place
relationships:
  verify:
  - UC-EDIT.ARRANGE-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance; client, for the outline.

**Setup:** a specification that has just been begun: its chapters, one of which inputs its sections from a file of their own, and two artifacts of one type, in the last chapter.

**Steps:**

1. Main flow, steps 1 to 3: in the outline, start an artifact from the empty chapter that inputs its sections. Expect the first type of the project proposed, and that chapter as its place. Save it, and expect it under that chapter in the outline.
2. Main flow, step 4: start an artifact, not from a chapter, and give it a type that the specification has no artifact of. Expect reqman to ask for its section, and no file written without one. Choose a section, save the artifact, and expect it there.
3. Main flow, step 5: drag one artifact of the last chapter to a place between two artifacts of another chapter. Expect the place marked as it is dragged, then the artifact there, with its identifier, its text and the references to it as they were.
4. First alternative flow: on a touch screen, and then with the keyboard alone, choose in the panel of the other artifact to move it, then a section and a place in it. Expect the artifact there.
5. Second alternative flow: drag an artifact, and press Escape. Expect no file changed.
6. Third alternative flow: undo the last move. Expect the files byte for byte as they were before it.
