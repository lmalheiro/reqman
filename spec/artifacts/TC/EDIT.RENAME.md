---
version: 1
status: draft
title: Renaming an artifact
relationships:
  verify:
  - UC-EDIT.RENAME-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance; client.

**Setup:** the sample project in a repository, with an accepted requirement on which a design and a test case rely.

**Steps:**

1. Main flow, steps 1 to 3: in the form of the accepted requirement, write another SUBID. Before the save, expect the new identifier at the version that the requirement has, and the number of references and files that follow. Save it, and expect the new identifier in the outline, in the graph and in every artifact that referred to it.
2. Main flow, step 4: display the design and the test case. Expect no mark on either, and the requirement shown as edited.
3. Main flow, step 5: open the page at an address that names the earlier identifier. Expect the requirement under its new identifier, and the new identifier in the address.
4. First alternative flow: give the requirement the type of a base requirement. Expect, before the save, a breach for each of its relationships that the new type may not hold.
5. Second alternative flow: write the key of another artifact, then the former key of another. Expect each refused, naming that artifact.
6. Third alternative flow: change the SUBID and the title. Expect the next version of the requirement, once.
7. Fourth alternative flow: give the requirement its earlier SUBID back, then undo each edit. Expect the files byte for byte as they were before the rename.
