---
version: 4
status: draft
title: Scanning for citations
relationships:
  satisfy:
  - ADR-CODE.CITATIONS-04
  trace:
  - SDS-INTEROP.PROJECTFILE-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The citation scan reads every file of the repository as text, finds the citations of artifacts, and builds the citation index ([ADR-CODE.CITATIONS-04](../ADR/CODE.CITATIONS.md)). The service and the reqman program run the same scan.

**Steps:**

1. List the files of the revision, or those of the working copy that Git does not ignore. Leave out the specification's directory ([SDS-INTEROP.LAYOUT-03](../SDS/INTEROP.LAYOUT.md)), every directory named `.agents` or `.claude` with what it holds, the files that the project file excludes, and those whose first eight kilobytes hold a zero byte.
2. Build one pattern for identifiers, from the prefixes that the project declares, and one for the form of test names that the project sets.
3. In each line, find: an implementation marker, a line that holds only a comment whose text is an identifier of a type whose role is implementation, a colon, a relationship kind, a target and an optional note ([FRE-CODE.MARKERS-01](../FRE/CODE.MARKERS.md)); a transition marker, a line that holds only a comment whose text is the word STATE followed by two states and a function; a test's name in the project's form; and any other identifier. A comment, here, is what follows a leader that comes first on its line after blanks: two slashes, a hash sign, two hyphens, a semicolon or a percent sign.
4. Record each citation with the key and version it cites, its file, its line and its kind.
5. From the index, report each citation of an identifier that no artifact bears, of a deprecated artifact, and of a superseded version, with the current version ([FRE-CODE.CITEDEPRECATED-01](../FRE/CODE.CITEDEPRECATED.md), [FRE-CODE.CITEFIX-02](../FRE/CODE.CITEFIX.md)).
6. Give each citation the link that the project's template makes from its path, line and revision ([FRE-CODE.SOURCELINK-01](../FRE/CODE.SOURCELINK.md)).

**Invariants:** the index of a revision depends on that revision's files alone, so a later scan reads only the files that have changed since an indexed revision, and keeps the rest of that revision's index.
