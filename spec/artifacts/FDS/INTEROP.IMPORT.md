---
version: 3
status: draft
title: Importing from reqman.sty
relationships:
  satisfy:
  - ADR-INTEROP.IMPORT-03
  trace:
  - SDS-INTEROP.LAYOUT-02
  - FDS-INTEROP.READ-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The command `reqman import` takes over a specification written with `reqman.sty`, whose LaTeX sources it leaves as they are ([ADR-INTEROP.IMPORT-03](../ADR/INTEROP.IMPORT.md)).

**Steps:**

1. Read the sources ([FDS-INTEROP.READ-01](INTEROP.READ.md)), with the predecessor's file of external links, and scan the source code for the links that its implementation markers declare ([FDS-CODE.SCAN-03](CODE.SCAN.md), [FRE-INTEROP.IMPORTLINKS-01](../FRE/INTEROP.IMPORTLINKS.md)).
2. Report each construct that the text format cannot express, with its artifact or section, its line there, and what readers see in its stead ([FRE-INTEROP.LOSSLOCATE-02](../FRE/INTEROP.LOSSLOCATE.md)). Its original text stays where it is ([FRE-INTEROP.LOSSORIGINAL-02](../FRE/INTEROP.LOSSORIGINAL.md)).
3. Check the specification, and compare its unmet obligations, unaccounted artifacts and orphans with those of the predecessor's JSON export, once the three differences of [FRE-INTEROP.IMPORTSAME-02](../FRE/INTEROP.IMPORTSAME.md) are applied to the export. Report each difference that remains.
4. Write the project file, unless there is one: a lasting identifier, the release of reqman, each type with the role that the reading gave it, for the maintainer to correct, and the paths that the citation scan leaves out. It goes into a first change set of the repository or, in the service, into the one change set that submits it with the sources.
