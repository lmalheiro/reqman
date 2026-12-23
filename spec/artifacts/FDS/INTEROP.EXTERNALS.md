---
version: 1
status: draft
title: Links outside the repository
relationships:
  satisfy:
  - ADR-INTEROP.IMPORT-03
  - ADR-VIEW.WORKSPACE-01
  trace:
  - SDS-INTEROP.LAYOUT-03
  - FDS-INTEROP.READ-01
  - FDS-INTEROP.IMPORT-03
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman takes the file of external links as a part of the specification ([SDS-INTEROP.LAYOUT-03](../SDS/INTEROP.LAYOUT.md)): each of its rows is a link between an artifact and what the repository does not hold, such as a standard or code kept elsewhere.

**Steps:**

1. Reading: with the LaTeX sources ([FDS-INTEROP.READ-01](INTEROP.READ.md)), read `NAME-externals.csv` beside the main file, if there is one. Its first line names the columns `Source_ID`, `Target_ID`, `Rel_Type`, `URL` and `Display`, as the predecessor's file does. Each further row is a link from its source to its target, of its kind, with the address and the words of its other end.
2. Checking: an end that is an identifier of a type that the project declares, other than an implementation type, names an artifact, and is checked as a reference is ([FRE-MODEL.DANGLING-02](../FRE/MODEL.DANGLING.md), [FRE-INTEROP.EXTVERSION-02](../FRE/INTEROP.EXTVERSION.md)). A row whose kind is no relationship kind of the model, or neither of whose ends names an artifact, breaks the format of the file.
3. Counting: a row that leads to an artifact at its current version meets the obligations of the artifact that a relationship of its kind from its source would meet ([FRE-MODEL.MET-01](../FRE/MODEL.MET.md)).
4. Showing: a client displays each row beside the artifact that it leads to or from, with its kind, the other end's words and, for a web page or a mail address, a link to it ([FRE-VIEW.EXTERNAL-01](../FRE/VIEW.EXTERNAL.md)).
5. Following: when an edit renames an artifact, the rows that name it take its new key ([FRE-EDIT.RENAMEREFS-01](../FRE/EDIT.RENAMEREFS.md)). When the artifact takes a new version, the rows that lead from it follow it, and those that lead to it keep the version that they name, as a citation in the code does ([FRE-CODE.CITEFIX-02](../FRE/CODE.CITEFIX.md)), until whoever keeps the row confirms that what it links still holds.
6. Copying: `reqman import` writes the rows into its copy in Markdown, as `externals.csv` beside the project file, where the commands read them ([FDS-INTEROP.IMPORT-03](INTEROP.IMPORT.md)).

**Invariants:** the rows keep their order and their bytes, but for the identifiers that an edit moves.
