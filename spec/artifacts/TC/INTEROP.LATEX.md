---
version: 3
status: draft
title: Importing from reqman.sty
relationships:
  verify:
  - FRE-INTEROP.IMPORTLINKS-01
  - FRE-INTEROP.IMPORTSAME-02
  - FRE-INTEROP.LOSSLOCATE-02
  - FRE-INTEROP.LOSSORIGINAL-02
  - FDS-INTEROP.IMPORT-03
  - FDS-INTEROP.READ-01
coverage:
  satisfy:
  - IMP
---

**Method:** surfaces, for `reqman import`, on a machine without TeX.

**Setup:** this specification's LaTeX sources at a tagged commit, with its file of external links, the markers of reqman's source code, and its JSON export; and a small specification whose bodies hold a table, a formula, a TikZ diagram and a macro of its own, one of whose sections uses that macro too, and one of whose types has a description that names no role.

**Steps:**

1. Import this specification. Expect its types with their roles, its chapters and sections as sections in their order, and each artifact where it stands, with its file and line, its identifier, status, stereotype, title, relationships, obligations and terminal marker ([FDS-INTEROP.READ-01](../FDS/INTEROP.READ.md)). Expect each LaTeX source byte for byte as it was, and a project file beside the main file ([FDS-INTEROP.IMPORT-03](../FDS/INTEROP.IMPORT.md)).
2. Expect the links of the file of external links and of the markers among the imported relationships ([FRE-INTEROP.IMPORTLINKS-01](../FRE/INTEROP.IMPORTLINKS.md)).
3. Request the checks. Expect the unmet obligations, unaccounted artifacts and orphans of the JSON export, but for the differences that the requirement allows ([FRE-INTEROP.IMPORTSAME-02](../FRE/INTEROP.IMPORTSAME.md)).
4. Import the small specification. Expect the table, the formula and the diagram read as such, and the type without a role given that of a requirement in the project file ([FDS-INTEROP.READ-01](../FDS/INTEROP.READ.md), [FDS-INTEROP.IMPORT-03](../FDS/INTEROP.IMPORT.md)). Expect each use of the macro reported with its artifact or section, its line and what readers see in its stead ([FRE-INTEROP.LOSSLOCATE-02](../FRE/INTEROP.LOSSLOCATE.md)), and still in its place in the source ([FRE-INTEROP.LOSSORIGINAL-02](../FRE/INTEROP.LOSSORIGINAL.md)).
5. In the small specification, in turn, leave an artifact's environment open, give two artifacts one key, and have the main file take in a file that is not there. Expect the reading to stop each time, with the file and the line ([FDS-INTEROP.READ-01](../FDS/INTEROP.READ.md)).
