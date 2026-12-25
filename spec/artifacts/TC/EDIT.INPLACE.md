---
version: 3
status: draft
title: Edits written in place
relationships:
  verify:
  - FRE-EDIT.INPLACE-01
  - FRE-EDIT.ADDITIONS-01
  - FRE-EDIT.BROKEN-01
  - FDS-EDIT.INPLACE-04
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library; API, for the steps that write files.

**Setup:** this specification, and a small one that is laid out in another way: obligations before relationships, statements indented and folded, and comments above statements, at the ends of their lines and in bodies.

**Steps:**

1. Write each artifact of both specifications back as it was read. Expect every file byte for byte as it was ([FDS-EDIT.INPLACE-04](../FDS/EDIT.INPLACE.md)).
2. In turn, alter an artifact's status, a word of its title, a line of its body, the target of a relationship and the note of an obligation. Expect only the passage that states it changed and, for the title and the body, the artifact's version and the references to it ([FRE-EDIT.INPLACE-01](../FRE/EDIT.INPLACE.md)). Take each edit back, and expect the files' first bytes ([FDS-EDIT.INPLACE-04](../FDS/EDIT.INPLACE.md)).
3. Check the small specification out as on Windows, with a carriage return before each line feed. Expect no artifact altered since the base. Alter a line of a body, and take the edit back. Expect every line to end so each time ([FDS-EDIT.INPLACE-04](../FDS/EDIT.INPLACE.md)).
4. In both specifications, add a relationship, an obligation with a long note, and an artifact. Expect each laid out as most of that specification: the order of its statements, the blank line between them, their indentation, and whether long ones are folded ([FRE-EDIT.ADDITIONS-01](../FRE/EDIT.ADDITIONS.md)).
5. For each construct that the design refuses, write a body, a title or a note that holds it. Expect the edit refused, with the construct and its place, and the files unchanged. Write the construct by hand into a copy of the files, and expect LaTeX to stop at it, or the reading not to give back what was written ([FRE-EDIT.BROKEN-01](../FRE/EDIT.BROKEN.md)). Give an artifact, in turn, a status, a stereotype, a kind of relationship and an identifier that hold a brace and an input, and expect each edit refused ([FDS-EDIT.INPLACE-04](../FDS/EDIT.INPLACE.md)).
6. Write a macro that the document does not define. Expect a doubt shown, and the edit written. Then give an artifact a construct of step 5 by hand, and alter its status. Expect the edit written ([FRE-EDIT.BROKEN-01](../FRE/EDIT.BROKEN.md)).
7. Edit an artifact whose body changes in its file meanwhile. Expect the edit refused, with the current text beside the author's. Edit it while another artifact of the same file changes there. Expect the edit written, and the other change kept ([FDS-EDIT.INPLACE-04](../FDS/EDIT.INPLACE.md)).
8. Make an edit that changes two files, of which one cannot be written. Expect both as they were ([FDS-EDIT.INPLACE-04](../FDS/EDIT.INPLACE.md)).
