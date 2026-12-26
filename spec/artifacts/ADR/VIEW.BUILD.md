---
version: 1
status: draft
title: PDF built by reqman's programs
relationships:
  satisfy:
  - HLR-VIEW.BUILD-01
  - FRE-VIEW.BUILDSAME-01
  - FRE-VIEW.BUILDSTATE-01
  - FRE-VIEW.BUILDFAIL-01
  - FRE-VIEW.BUILDKEEP-01
  - FRE-VIEW.BUILDSTOP-01
  - FRE-VIEW.BUILDWHO-01
  trace:
  - ADR-ARCH.INSTALL-02
  - ADR-VIEW.CONSENT-01
  - ADR-VIEW.DOWNLOAD-03
  - ADR-VIEW.PUBLISH-03
coverage:
  satisfy:
  - FDS
---

**Decision:** reqman builds the PDF with the programs that it brings for the drawings already: pdfLaTeX, and its own copy of the predecessor's post-processor, with Graphviz.

- It runs LaTeX in passes, and the post-processor after each, until there is nothing new for LaTeX to read. `latexmk` does the same in the predecessor's toolchain.
- It runs no program that comes with the specification ([REQ-VIEW.BUILDOWN-01](../REQ/VIEW.BUILDOWN.md)).
- It works on a copy of the sources, in a directory outside the project, and writes nothing in the project but the whole PDF: beside the main file, where the user's own build leaves it, and where a client looks for it ([ADR-VIEW.DOWNLOAD-03](VIEW.DOWNLOAD.md)).
- The operating system holds these programs to the files of the specification, as when LaTeX draws ([REQ-INTEROP.SANDBOX-01](../REQ/INTEROP.SANDBOX.md)). Where it does not, reqman builds only what its user allowed it to draw: the one answer covers both ([ADR-VIEW.CONSENT-01](VIEW.CONSENT.md)).
- The build runs beside everything else that the service does, one at a time, and tells each client how far it has come.

**Context:** [HLR-VIEW.BUILD-01](../HLR/VIEW.BUILD.md). The predecessor's toolchain builds a document with `latexmk`, a program in Perl. Its build file, a program too, and the post-processor that this runs come with the project. The installer for Windows brings neither `latexmk` nor Perl. When this was tried on specifications that are written with the toolchain, reqman's own programs gave the text of the projects' builds.

**Alternatives:**

- `latexmk` with the project's build file: the project's own build in every case, but whoever builds a specification would run the programs of the people who wrote it, and the installer for Windows would bring Perl.
- `latexmk` with a build file of reqman's: no program of the project's, but Perl on Windows all the same, for a loop of a few lines, and no way to tell how far the build has come.
- LaTeX alone: the document would lack its diagrams, its tables and its report, which the post-processor writes.
- The diagrams and the tables written by reqman, as [ADR-VIEW.PUBLISH-03](VIEW.PUBLISH.md) has it: one program fewer, but reqman does not write them yet. The build can take them over once it does.
- A build after each saved edit, as editors for LaTeX offer it: a PDF that is never old, but a processor that is busy for minutes, for a document that nobody may have asked for.

**Consequences:**

- Where the project's own build also runs BibTeX, or makes an index, the PDF has what these gave when that build last ran, or goes without it. A document for another engine than pdfLaTeX may not come out at all. reqman names the references that lead nowhere.
- A project that has altered its copy of the post-processor gets what reqman's copy writes.
- The first build of a document takes as long as one in a fresh clone. The next ones, until the service ends, start from what LaTeX wrote in the last whole one, and take fewer passes.
- Links to source code lead to the code host that the repository names as its origin. Without one, the PDF names the places alone, since a link would tell the directories of the machine that built it.
