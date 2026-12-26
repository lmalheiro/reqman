---
version: 1
status: draft
title: Building the PDF
relationships:
  satisfy:
  - ADR-VIEW.BUILD-01
  - REQ-VIEW.BUILDOWN-01
  - REQ-INTEROP.SANDBOX-01
  trace:
  - FDS-VIEW.CONSENT-01
  - FDS-VIEW.DOCDOMAIN-01
  - FDS-VIEW.DOWNLOAD-03
  - FDS-VIEW.PICTURE-03
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The service of a workstation builds the PDF of its specification when a user requests it from the menu of the project ([ADR-VIEW.BUILD-01](../ADR/VIEW.BUILD.md)).

**Steps:**

1. The menu of the project holds an item that requests a build ([FDS-EDIT.SWITCH-02](EDIT.SWITCH.md)). The page shows it to each user whose role lets them edit the specification, and the service refuses the request of anybody else ([FRE-VIEW.BUILDWHO-01](../FRE/VIEW.BUILDWHO.md)). The role alone counts: a specification that opens for reading alone, since it lies in no repository, is built too. The request names no file. The item says so where there are unsaved edits, which the PDF will lack.
2. The service reads the files again, and notes the time. It makes a directory outside the project, and puts the sources there as it has read them, each under its path in the repository. Beside the copy of the main file, it puts each file that LaTeX reads back, such as the table of contents: as the last whole build has left it, or empty before the first.
3. LaTeX runs in the directory of the main file, from which the document names its files. It writes beside the copy of the main file, where it also looks first for what it reads. What an earlier build has left in the project is therefore not read; what the post-processor writes goes to a directory of a name that no project has, for the same reason. What another program than these makes is read where the project's own build has left it beside the main file, such as the bibliography of BibTeX.
4. After each pass, reqman's copy of the post-processor writes the diagrams, the tables and the report from what LaTeX noted of the artifacts. It runs no Git: reqman gives it the implementation markers of its own scan ([FDS-CODE.SCAN-04](CODE.SCAN.md)), each with its address on the code host that the repository names as its origin, where reqman knows that host.
5. Another pass follows if a file that LaTeX reads back has changed since it read it, up to ten passes in all. The first pass of the first build therefore writes no PDF: a second is sure to follow. A document that has not settled after the last pass is taken as it is, and the notice at the end says so.
6. The PDF of the last pass takes, in one step, the place of the one beside the main file, with the time that step 2 noted: a source that was saved since then is newer ([FRE-VIEW.PDFAGE-01](../FRE/VIEW.PDFAGE.md)). What LaTeX reads back is kept outside the project for the next build, until the service ends.

**Progress:** while the build is under way, each answer of the service about changed files ([FDS-INTEROP.NOTICE-01](INTEROP.NOTICE.md)) says which pass LaTeX is at, which page it has come to, and how many pages the pass before had. The foot of the list on the left shows them in the place of the PDF's state ([FDS-VIEW.DOWNLOAD-03](VIEW.DOWNLOAD.md)), and the item in the menu stops the build. Once it has ended, a notice says so to whoever requested it.

**Confinement:** LaTeX runs as [FDS-VIEW.PICTURE-03](VIEW.PICTURE.md) has it, and so does the post-processor, since the macros of the document write what it reads. LaTeX also opens the files that the sources name above the directory of the main file, such as a picture that two documents share, where they lie in the project. Where the system does not hold them, the service first asks for the word of the workstation's user ([FDS-VIEW.CONSENT-01](VIEW.CONSENT.md)), and builds nothing for the users of a shared editor. A program that is not done after ten minutes is stopped.

**Failures:** LaTeX ends at its first error. The service then tells its message, the file and the line, and the artifact or the section that this line belongs to, to which the page leads ([FRE-VIEW.BUILDFAIL-01](../FRE/VIEW.BUILDFAIL.md)). An error over a number that a later pass may write, such as the page of a reference, counts only once nothing changes any more. The service tells what is missing where the machine lacks a program, and why the PDF cannot take its place. While another program keeps the PDF open and Windows therefore lets nobody replace it, the build waits, and asks to have it closed there. The page shows a failure until the next build, or until its user dismisses it. A reference that leads nowhere fails no build: the notice at its end names it.

**Invariants:**

- One build is under way at a time. A request meanwhile starts no other.
- The build changes no file of the project but the PDF, and that only once the new one is whole ([FRE-VIEW.BUILDKEEP-01](../FRE/VIEW.BUILDKEEP.md)).
- It raises no revision of the specification, and keeps no other request waiting.
- It ends with the service, as when the desktop client turns to another specification, and when a user stops it ([FRE-VIEW.BUILDSTOP-01](../FRE/VIEW.BUILDSTOP.md)): its programs with it, and its directory.
