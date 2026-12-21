---
version: 1
status: draft
title: Placing and moving artifacts
relationships:
  verify:
  - FRE-EDIT.PLACE-01
  - FRE-EDIT.NOPLACE-01
  - FRE-EDIT.INSECTION-01
  - FRE-EDIT.MOVE-01
  - FRE-EDIT.INOUTLINE-01
  - FDS-EDIT.ARRANGE-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library and of the front end; API, for the steps that write files; client, for the outline.

**Setup:** this specification, and a small one whose chapters differ: one holds text, one sections alone, one inputs its sections from a file of their own, one is empty, and one inputs a figure into its text.

**Steps:**

1. In both specifications, add an artifact at the end of the text of each section in turn. Expect it in that section, after the artifacts that stand there, and no other line changed ([FRE-EDIT.PLACE-01](../FRE/EDIT.PLACE.md), [FDS-EDIT.ARRANGE-01](../FDS/EDIT.ARRANGE.md)). Add one before, and one after, an artifact that has a comment above it. Expect the comment still right above that artifact ([FDS-EDIT.ARRANGE-01](../FDS/EDIT.ARRANGE.md)).
2. Save a new artifact of a type that the specification has none of, without a place. Expect it refused, and the question which section it goes to ([FRE-EDIT.NOPLACE-01](../FRE/EDIT.NOPLACE.md)). Save one at the end of a section, and one after an artifact, that are gone from the files. Expect each refused, at the field of the place, and no file changed ([FDS-EDIT.ARRANGE-01](../FDS/EDIT.ARRANGE.md)).
3. Start an artifact from a section that holds artifacts, from an empty one beside it, from the chapter around both, and from a chapter that holds none. Expect the section as its place each time; the type of most artifacts in the first section, in the second and in the third case that of most around it, and in the last the first type of the project; and a domain in the first case alone ([FRE-EDIT.INSECTION-01](../FRE/EDIT.INSECTION.md)).
4. For a new artifact and for one that moves, read the places offered. Expect every section of the document, and in each its end, the place before its first artifact and the one after each. For the artifact that moves, expect none beside itself, and none beside another where it stands already ([FDS-EDIT.ARRANGE-01](../FDS/EDIT.ARRANGE.md)).
5. Move artifacts within a section, to another section and to another file, some with comments above them and at their ends. Expect each at its new place, its lines and comments byte for byte as they were, and no other line changed but blank ones ([FRE-EDIT.MOVE-01](../FRE/EDIT.MOVE.md)).
6. After each move, expect the identifier and the references to it as they were ([FRE-EDIT.MOVE-01](../FRE/EDIT.MOVE.md)). Undo the move, and expect the files' first bytes. Move an artifact to where it stands, and expect no file written, and a message that says so ([FDS-EDIT.ARRANGE-01](../FDS/EDIT.ARRANGE.md)).
7. In the outline, drag an artifact to a place between two others, to the title of a section, to a place that shows only once the list has scrolled, and into a section that is closed. Expect each place marked, and the artifact there once it is let go of ([FRE-EDIT.INOUTLINE-01](../FRE/EDIT.INOUTLINE.md)). Press it and let go without moving. Expect it displayed, and no file changed ([FDS-EDIT.ARRANGE-01](../FDS/EDIT.ARRANGE.md)).
