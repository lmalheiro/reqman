---
version: 2
status: draft
title: Importing from reqman.sty
relationships:
  verify:
  - FRE-INTEROP.IMPORTLINKS-01
  - FRE-INTEROP.IMPORTSAME-02
  - FRE-INTEROP.LOSSLOCATE-02
  - FRE-INTEROP.LOSSORIGINAL-02
  - FDS-INTEROP.IMPORT-02
coverage:
  satisfy:
  - IMP
---

**Method:** surfaces, for `reqman import`, on a machine without TeX.

**Setup:** this specification's LaTeX sources at a tagged commit, with its file of external links, the markers of reqman's source code, and its JSON export; and a small specification whose bodies hold a TikZ figure, a macro of its own, and a table, and one of whose sections holds another TikZ figure.

**Steps:**

1. Import this specification. Expect its types, its chapters and sections as sections in their order, and each artifact where it stands, with its identifier, status, stereotype, title, relationships, obligations and terminal marker ([FDS-INTEROP.IMPORT-02](../FDS/INTEROP.IMPORT.md)).
2. Expect the links of the file of external links and of the markers among the imported relationships ([FRE-INTEROP.IMPORTLINKS-01](../FRE/INTEROP.IMPORTLINKS.md)).
3. Request the checks. Expect the unmet obligations, unaccounted artifacts and orphans of the JSON export, but for the differences that the requirement allows ([FRE-INTEROP.IMPORTSAME-02](../FRE/INTEROP.IMPORTSAME.md)).
4. Import the small specification. Expect the table converted, and the figures and the macro each reported with its artifact or section, its line there and what was kept in its stead ([FRE-INTEROP.LOSSLOCATE-02](../FRE/INTEROP.LOSSLOCATE.md)), and kept with its artifact or section in a block marked as LaTeX ([FRE-INTEROP.LOSSORIGINAL-02](../FRE/INTEROP.LOSSORIGINAL.md)).
