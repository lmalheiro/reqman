---
version: 2
status: draft
title: Files of a specification
relationships:
  verify:
  - SDS-INTEROP.LAYOUT-02
  - SDS-INTEROP.PROJECTFILE-02
  - FRE-INTEROP.STABLE-01
  - FRE-INTEROP.EDITABLE-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library; surfaces, with a repository in the fixtures.

**Steps:**

1. Create a project, and write into it the types, sections, artifacts and records of the sample project. Expect a main file that loads the package, declares the types and opens the chapters in their order; each artifact as an environment in its section, its statements after its body; a project file with the tables of its design; and a file per record under its kind's directory ([SDS-INTEROP.LAYOUT-02](../SDS/INTEROP.LAYOUT.md), [SDS-INTEROP.PROJECTFILE-02](../SDS/INTEROP.PROJECTFILE.md)). Expect LaTeX to make a PDF of it without an error.
2. Validate the project file and the records against the release's schemas, after adding an unknown key to the project file and to one record. Expect the two keys reported, and nothing else ([SDS-INTEROP.LAYOUT-02](../SDS/INTEROP.LAYOUT.md)).
3. Take out of the project file each key in turn, then take the file away. Expect the specification read each time, with reqman's default in place of what is missing ([SDS-INTEROP.PROJECTFILE-02](../SDS/INTEROP.PROJECTFILE.md)).
4. Accept a change set that alters one artifact's body and one section's prose, and adds a relationship to another artifact. Expect the commit to change only those lines, the relationship after those that the artifact had, and every other byte unchanged ([FRE-INTEROP.STABLE-01](../FRE/INTEROP.STABLE.md)).
5. Edit each kind of file with a plain text editor's operations, and read the specification. Expect each edit read as made ([FRE-INTEROP.EDITABLE-01](../FRE/INTEROP.EDITABLE.md)).
6. Write records on two branches and merge them. Expect no two records with the same file name, and their names in the order of their times; then alter a record's file, and expect a blocking breach ([SDS-INTEROP.LAYOUT-02](../SDS/INTEROP.LAYOUT.md)).
7. Rename the project. Expect its lasting identifier unchanged ([SDS-INTEROP.PROJECTFILE-02](../SDS/INTEROP.PROJECTFILE.md)).
