---
version: 1
status: draft
title: Rich content of a body
relationships:
  verify:
  - FRE-EDIT.FORMAT-01
  - FRE-EDIT.MATH-01
  - FRE-EDIT.DIAGRAM-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library; client, for the preview.

**Steps:**

1. Write a body that holds emphasis, monospaced text, links, ordered and unordered lists nested three deep in one another, a table, and a source-code excerpt indented with spaces and with tabs. Expect it read back byte for byte, each element rendered, and the excerpt's line breaks and indentation kept ([FRE-EDIT.FORMAT-01](../FRE/EDIT.FORMAT.md)).
2. Write in bodies each formula of the amsmath package's user guide. Expect each rendered without an error ([FRE-EDIT.MATH-01](../FRE/EDIT.MATH.md)).
3. Write in a body a sequence diagram, a state machine diagram, a class diagram and a flowchart, as text. Expect each drawn in the preview and in a published document ([FRE-EDIT.DIAGRAM-01](../FRE/EDIT.DIAGRAM.md)).
