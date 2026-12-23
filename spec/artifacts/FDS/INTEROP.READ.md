---
version: 1
status: draft
title: Reading the LaTeX sources
relationships:
  satisfy:
  - ADR-INTEROP.FORMAT-03
  trace:
  - SDS-INTEROP.LAYOUT-03
  - SDS-INTEROP.PROJECTFILE-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman reads a specification from its LaTeX sources as data, without running TeX ([ADR-INTEROP.FORMAT-03](../ADR/INTEROP.FORMAT.md)).

**Steps:**

1. Take as the main file the one that the user names, or else the LaTeX file nearest to the repository's root that holds a document and declares a type. Read the project file, if there is one, and otherwise take reqman's defaults ([SDS-INTEROP.PROJECTFILE-02](../SDS/INTEROP.PROJECTFILE.md)).
2. Take each type declaration as a type of the project. Its role is that of its entry in the project file, or else the one that the words before the colon of its description name, or its stereotype, or else requirement ([FRE-MODEL.TYPEROLE-01](../FRE/MODEL.TYPEROLE.md)).
3. Follow the document from its beginning, and each file that it takes in, in their order. Leave comments out, and count the lines they stand on. Each heading, from a chapter's to a subsubsection's, opens a section within the one above it. What stands between headings and artifacts is the section's prose.
4. Take each `requirement` environment as an artifact, in the section where it stands: its identifier, status, stereotype and title from its arguments, its relationships, obligations and terminal marker from its statements, and the rest as its body.
5. Convert each body, and the prose of each section, to Markdown, with the constructs of the text format. A reference to a label becomes the name of what the label stands at: the caption of a figure or a table, or the title of a section or an artifact.
6. Keep each construct outside the text format with its original text, and report it with its artifact or section, its line, and what readers see in its stead: the picture that LaTeX draws ([FDS-VIEW.PICTURE-02](VIEW.PICTURE.md)), or the text that the construct holds.

**Failures:** an environment that does not end, an argument that is missing, an identifier outside the grammar, an unknown status, a second artifact with the same key and a file that is not there stop the reading, with the file and the line. A client that has the specification open goes on showing the last state that could be read, and says why.

**Invariants:** the reading runs no program, and alters no file. It knows the file and the line of each artifact, heading and passage, so every breach and every reported construct names its place. The same files give the same state.
