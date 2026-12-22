---
version: 1
status: draft
title: Places chosen in the outline
relationships:
  satisfy:
  - FRE-EDIT.PLACE-01
  - FRE-EDIT.NOPLACE-01
  - FRE-EDIT.INSECTION-01
  - FRE-EDIT.MOVE-01
  - FRE-EDIT.INOUTLINE-01
  trace:
  - ADR-EDIT.INPLACE-01
  - ADR-EDIT.PROPOSE-01
  - ADR-VIEW.WORKSPACE-01
coverage:
  satisfy:
  - FDS
---

**Decision:** an author chooses the place of an artifact in the outline of the document, or in two fields, and reqman moves an artifact by moving its lines in the files.

- A place is named by what it is at: the end of a section's text, or one side of an artifact ([FRE-EDIT.PLACE-01](../FRE/EDIT.PLACE.md)). The service finds its position in the files as it writes, so a place holds although the files have changed since it was chosen.
- In the outline, each section has a control that starts an artifact in it ([FRE-EDIT.INSECTION-01](../FRE/EDIT.INSECTION.md)), and an artifact is dragged from place to place ([FRE-EDIT.INOUTLINE-01](../FRE/EDIT.INOUTLINE.md)). Two fields, for the section and for the place in it, serve the form of a new artifact, the keyboard and a finger.
- A move is an edit of its own, which is written as soon as the place is chosen. The artifact's lines, with the comments that belong to them, go to the new place byte for byte ([FRE-EDIT.MOVE-01](../FRE/EDIT.MOVE.md)).
- Where nothing suggests a place, the form asks for one ([FRE-EDIT.NOPLACE-01](../FRE/EDIT.NOPLACE.md)).

**Context:** [HLR-EDIT.PLACE-01](../HLR/EDIT.PLACE.md). The files hold the document in the order in which it is read ([ADR-INTEROP.FORMAT-03](INTEROP.FORMAT.md)), so an artifact stands where its lines do: in the main file, or in one that a chapter inputs. Prose, headings and comments stand between the artifacts.

**Alternatives:**

- The place as a field in the form of every artifact: one way for new artifacts and old ones, but a move would wait until the author saves the form, and could not be undone apart from what else they changed there.
- Buttons that move an artifact up or down by one place: easy to reach, but another chapter lies many steps away, and each step writes the files.
- The last section of the document where nothing suggests a place: the form never asks, but the author finds the artifact only by searching for it.

**Consequences:** in a pull request, a move reads as lines taken out in one place and put in at another, although no artifact has changed. Prose that stands between two artifacts belongs to neither, and stays when one of them moves. The sections themselves are still added, named and ordered in the files. reqman creates no file either: an artifact that goes to a chapter without a file of its own stands in the main file, under the chapter's title.
