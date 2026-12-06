---
version: 2
status: draft
title: Importing from reqman.sty
relationships:
  satisfy:
  - ADR-INTEROP.IMPORT-02
  trace:
  - SDS-INTEROP.LAYOUT-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The command `reqman import` reads a specification written with `reqman.sty` from its LaTeX sources, without running TeX, and writes it in reqman's format ([ADR-INTEROP.IMPORT-02](../ADR/INTEROP.IMPORT.md)).

**Steps:**

1. Read the main file. Take each type declaration as a type of the project file, and follow the inputs of the chapters, in their order, to the narrative sections.
2. Read each chapter and section as a section's file, its prose converted to Markdown, and each requirement environment as an artifact, placed where it stands, with its identifier, status, stereotype, title, relationships, obligations and terminal marker.
3. Convert each body, and the prose of each section, with the mapping of the predecessor's post-processor, extended to tables and mathematics. Keep each construct that the mapping cannot express in a fenced block marked as LaTeX, and report it with its artifact or section, its line there, and what was kept in its stead ([FRE-INTEROP.LOSSORIGINAL-02](../FRE/INTEROP.LOSSORIGINAL.md), [FRE-INTEROP.LOSSLOCATE-02](../FRE/INTEROP.LOSSLOCATE.md)).
4. Add the links of the predecessor's file of external links, and those that the implementation markers in the source code declare ([FRE-INTEROP.IMPORTLINKS-01](../FRE/INTEROP.IMPORTLINKS.md)).
5. Check the result, and compare its unmet obligations, unaccounted artifacts and orphans with those of the predecessor's JSON export, once the three differences of [FRE-INTEROP.IMPORTSAME-02](../FRE/INTEROP.IMPORTSAME.md) are applied to the export. Report each difference that remains.
6. Write the files to a working copy, for a first change set, or, in the service, submit them as one change set.
