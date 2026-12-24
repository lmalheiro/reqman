---
version: 1
status: draft
title: Placing and moving an artifact
relationships:
  satisfy:
  - ADR-EDIT.ARRANGE-01
  trace:
  - FDS-EDIT.INPLACE-03
  - FDS-EDIT.PROPOSE-02
  - FDS-EDIT.KEEP-01
  - SDS-VIEW.WORKSPACE-05
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The client names a place by the section or the artifact that it is at, and the service finds its position in the files ([ADR-EDIT.ARRANGE-01](../ADR/EDIT.ARRANGE.md)).

**Steps:**

1. The end of a section's text: read the main file, and each file that it inputs, in the order in which LaTeX reads them. The text ends after its last word or artifact before the next heading, or after the title if it says nothing. Where a chapter inputs its sections from a file of their own, its text ends in that file, before the first section and after the comment that opens the file.
2. Beside an artifact: its lines are those of its environment, the lines of comment right above it, unless they open the file, and a comment that ends its last line. The places beside it are before and after these lines.
3. To move an artifact, take its lines out and put them in at the new place, in the same file or in another, with a blank line on each side. Where nothing but blank lines and comments lies between the two places, write nothing, and say that the artifact stands there already.
4. A section starts an artifact by the control beside its title in the outline, by the one in the head of its panel, and by the key N while the panel displays it. The artifact gets the type and the domain that [FRE-EDIT.INSECTION-01](../FRE/EDIT.INSECTION.md) gives. Its place stays when the author gives it another type or domain.
5. A mouse that presses an artifact in the outline, and moves by 6 pixels, carries it. A label at the pointer names the artifact, and says where it would go. A line marks that place: before the artifact under the pointer in the upper half of its row, and after it in the lower half. Over the title of a section, the title is marked, for the end of the section's text. No place is marked beside an artifact where the one carried stands already. Within 40 pixels of an edge of the list, the list scrolls. A closed section opens after 0.6 seconds under the pointer.
6. Letting go of the artifact at a marked place moves it. The service writes the move at once, as it writes any edit ([FDS-EDIT.INPLACE-03](EDIT.INPLACE.md), step 8), and the page displays the artifact, with its row in view in the outline, and offers to undo the move. The key Escape, or letting go elsewhere, leaves the artifact where it stands.

**The two fields:** the form of a new artifact has a field for the section, and one for the place in it. So has the dialog that moves an artifact, which starts from where the artifact stands. The key M opens it, and so do the artifact's menu and a control in the head of its panel. The first field lists every section of the document, each under the one that holds it. The second offers the end of the section's text, the place before its first artifact, and the one after each. The dialog leaves out the places beside other artifacts where the one that moves stands already.

**Failures:** a new artifact that has no place is not written, nor is one whose place is gone from the files, with its section or its neighbour. The form says so at the field of the place. A finger scrolls the outline and carries nothing. It has the two fields.

**Invariants:** a move changes no byte of the artifact's lines and, of the others, blank ones alone. It changes no identifier. Undoing it gives the files their earlier bytes.
