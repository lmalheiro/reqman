---
version: 1
status: draft
title: Put artifacts in their place
relationships:
  refine:
  - HLR-EDIT.PLACE-01
coverage:
  verify:
  - TC
---

An author adds requirements to the chapters that they belong to, and moves one that stands in the wrong chapter.

**Actor:** an author, a human user.

**Main flow:**

1. The author opens the outline of a specification that has just been begun. It shows the chapters of the document, most of them empty.
2. The author starts an artifact from the chapter of the high-level requirements, which is empty. reqman opens a new artifact that goes to that chapter, and proposes the first type that the project declares.
3. The author writes the SUBID, the title and the body, and saves the artifact. The outline shows it in its chapter.
4. The author starts another artifact, not from a chapter, and gives it a type that the specification has no artifact of yet. Nothing tells where it goes, so reqman asks. The author chooses a section among those of the whole document, and saves the artifact.
5. In the outline, the author sees that an older artifact stands in the wrong chapter. They drag it to the right one, and reqman shows where it would go as they drag. They let go of it between two artifacts, and reqman moves it there.

**Alternative flows:**

- At step 5, the author works on a phone, or with the keyboard alone. They choose in the artifact's panel to move it, then choose the section and the place in it.
- At step 5, the author thinks better of it as they drag, and presses Escape. The artifact stays where it stands.
- After step 5, the author finds that the artifact stood better where it was, and undoes the move.

**Outcome:** each artifact stands in the chapter where a reader looks for it, and none took a new version to get there.
