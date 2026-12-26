---
version: 2
status: draft
title: Renames and former keys
relationships:
  verify:
  - FRE-EDIT.RENAME-01
  - FRE-EDIT.RENAMEREFS-01
  - FRE-MODEL.RENAMED-01
  - FRE-MODEL.FORMERKEY-02
  - FRE-MODEL.FORMERTAKEN-01
  - FRE-MODEL.FORMERFOUND-01
  - FRE-CODE.CITEFIX-02
  - FDS-EDIT.RENAME-02
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library, of the reading of LaTeX, of the editor's service and of the front end; the command-line interface, on repositories made for the test.

**Setup:** this specification, and a small one in a repository whose main line holds a need, a design that refers to it, code that cites the design and a test case of the design.

**Steps:**

1. In the form of the need, write another SUBID. Expect the check to give the new identifier at the version that the need has, and the number of references and files that follow. Save it. Expect the header with the new identifier, the record of the earlier key right under it, every reference with the new identifier, and no other line changed ([FRE-EDIT.RENAME-01](../FRE/EDIT.RENAME.md), [FRE-EDIT.RENAMEREFS-01](../FRE/EDIT.RENAMEREFS.md), [FDS-EDIT.RENAME-02](../FDS/EDIT.RENAME.md)). Rename an artifact that the main line does not hold, and expect no record.
2. After step 1, expect the need shown as edited, not altered, and with no difference, and no artifact that refers to it shown as altered or affected. Between the two states, expect no version generated, no alteration and no breach ([FRE-MODEL.RENAMED-01](../FRE/MODEL.RENAMED.md)).
3. Alter the title of the renamed need, then its body. Expect its next version, once; its difference from the need of the main line; and the design affected ([FRE-MODEL.RENAMED-01](../FRE/MODEL.RENAMED.md)).
4. Give the need its earlier SUBID, title and body back, then undo each edit. Expect the files byte for byte as they were at each step back ([FDS-EDIT.RENAME-02](../FDS/EDIT.RENAME.md)).
5. On a branch, write another identifier into the header of an artifact in LaTeX, without the earlier key and then with it, and do the same to the file of one in the copy in Markdown. Expect the check of the change to fail the first time, naming both keys, and to pass the second ([FRE-MODEL.FORMERKEY-02](../FRE/MODEL.FORMERKEY.md)). Remove an artifact, and add one with other words. Expect no rename.
6. Give an artifact a key that another keeps as a former key, as a new artifact and as a rename; give two artifacts the same former key; and give an artifact its own key as a former key. Expect each refused, naming the artifacts ([FRE-MODEL.FORMERTAKEN-01](../FRE/MODEL.FORMERTAKEN.md)).
7. Name a former key in a relationship, in a reference, in an obligation and in a citation in code. Expect each reported as stale, with the current identifier, and none as unknown or planned ([FRE-EDIT.RENAMEREFS-01](../FRE/EDIT.RENAMEREFS.md), [FRE-CODE.CITEFIX-02](../FRE/CODE.CITEFIX.md)). Generate the edits of the change set, and expect the relationship and the reference to name the current identifier, the link to its file included.
8. Ask for the history, the context and the impact of an artifact by its former key, and open the page at an address and a pin that name it. Expect the artifact under its current identifier, with its versions from before the rename, and the current key in the address and the pin ([FRE-MODEL.FORMERFOUND-01](../FRE/MODEL.FORMERFOUND.md)). Expect a suspect mark made before the rename, and a review that names either key, to hold for the artifact.
9. Read the LaTeX sources of this specification, give each artifact a former key and take it away again. Expect each record read back as it was written, then the earlier bytes ([FDS-EDIT.RENAME-02](../FDS/EDIT.RENAME.md)).
