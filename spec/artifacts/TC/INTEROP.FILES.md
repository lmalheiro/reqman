---
version: 1
status: draft
title: Files of a specification
relationships:
  verify:
  - SDS-INTEROP.LAYOUT-01
  - SDS-INTEROP.PROJECTFILE-01
  - FRE-INTEROP.STABLE-01
  - FRE-INTEROP.EDITABLE-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library; surfaces, with a repository in the fixtures.

**Steps:**

1. Write the sample project. Expect the project file with the tables of its design, a file per artifact under its type's directory, a file per section, a file per record under its kind's directory, and each artifact's front matter with its keys in the design's order ([SDS-INTEROP.LAYOUT-01](../SDS/INTEROP.LAYOUT.md), [SDS-INTEROP.PROJECTFILE-01](../SDS/INTEROP.PROJECTFILE.md)).
2. Validate the files against the release's schemas, after adding an unknown key to an artifact's front matter. Expect that key reported, and nothing else ([SDS-INTEROP.LAYOUT-01](../SDS/INTEROP.LAYOUT.md)).
3. Accept a change set that alters one artifact's body and one section's prose, and adds a key to another artifact's front matter. Expect the commit to change only those lines, the key in its place, and every other byte unchanged ([FRE-INTEROP.STABLE-01](../FRE/INTEROP.STABLE.md)).
4. Edit each kind of file with a plain text editor's operations, and read the specification. Expect each edit read as made ([FRE-INTEROP.EDITABLE-01](../FRE/INTEROP.EDITABLE.md)).
5. Write records on two branches and merge them. Expect no two records with the same file name, and their names in the order of their times; then alter a record's file, and expect a blocking breach ([SDS-INTEROP.LAYOUT-01](../SDS/INTEROP.LAYOUT.md)).
6. Rename the project. Expect its lasting identifier unchanged ([SDS-INTEROP.PROJECTFILE-01](../SDS/INTEROP.PROJECTFILE.md)).
