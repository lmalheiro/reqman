---
version: 1
status: draft
title: PDF built from the project menu
relationships:
  trace:
  - HLR-VIEW.DOWNLOAD-01
  - HLR-ARCH.STANDALONE-01
coverage:
  refine:
  - UC-VIEW.BUILD-01: Show an author who has edited a specification building its PDF from the menu of the project, on Windows and on Linux, and downloading it.
  deriveReqt:
  - FRE-VIEW.BUILDSTATE-01: Show the user that a build is under way, which can take minutes, and when it has ended.
  - FRE-VIEW.BUILDFAIL-01: Settle what the user learns where LaTeX stops at an error, and which PDF a client offers then.
  - FRE-VIEW.BUILDSAME-01: "Settle what the PDF holds: on each system, what the project's own build gives, with the diagrams and the tables that its toolchain writes."
  - FRE-VIEW.BUILDWHO-01: Settle who may request a build in an editor that the user of a workstation shares.
  satisfy:
  - ADR-VIEW.BUILD-01: Decide what builds the PDF on each system, since ADR-VIEW.DOWNLOAD-02 has reqman build none and the installer for Windows brings no latexmk, and which programs that come with a specification a build may run.
---

WHEN a human user requests, from the menu of the project, a build of the PDF of the specification that a client displays, reqman shall build that PDF from the current sources of the specification, on Microsoft Windows and on Linux.

The menu of the project is the one in which a client offers that PDF for download ([HLR-VIEW.DOWNLOAD-01](VIEW.DOWNLOAD.md)). The current sources are the specification's files as they stand when the user requests the build, without the edits that nobody has saved yet. Linux stands for the distributions for which reqman has a version. On each system, the build takes no other software to install ([HLR-ARCH.STANDALONE-01](ARCH.STANDALONE.md)).

*Rationale:* the stakeholder's request of 26 December 2026, for version 0.4 of reqman. Until that version, the user builds the PDF outside reqman ([ADR-VIEW.DOWNLOAD-02](../ADR/VIEW.DOWNLOAD.md)): an author who edits in a client turns to another program to see the document that their edits make, and on Windows has to install a distribution of LaTeX first. A build is less than a publication ([HLR-VIEW.DOCUMENT-01](VIEW.DOCUMENT.md)), which also gives an HTML document, and can take a release of the specification.
