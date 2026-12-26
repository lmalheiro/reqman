---
version: 1
status: draft
title: Build the PDF after an edit
relationships:
  refine:
  - HLR-VIEW.BUILD-01
coverage:
  verify:
  - TC
---

An author builds the PDF of a specification in the client in which they have edited it, and downloads the document that their edits make.

**Actors:** an author, a human user, on Windows or on Linux, on a machine where nothing but reqman has been installed for the specification.

**Main flow:**

1. The author saves the last of their edits. reqman shows that the sources are newer than the PDF.
2. The author requests a build from the menu of the project. reqman shows that the build is under way, and how far it has come.
3. The author goes on reading and editing the specification meanwhile.
4. The build ends. reqman shows the new PDF with its time, without a request of the author's.
5. The author downloads the PDF, and finds their edits in it, with the diagrams, the tables and the report that the toolchain makes from them.

**Alternative flows:**

- At step 2, the operating system does not hold LaTeX to the files of the specification, and the author has not allowed reqman to run it on this one. reqman asks them, and starts the build once they agree ([REQ-VIEW.CONSENT-01](../REQ/VIEW.CONSENT.md)).
- At step 3, the author saves another edit. The build goes on with the sources as they were at the request, and reqman shows, once it has ended, that the sources are newer than the PDF.
- At step 3, the author notices a mistake in what they have saved, and stops the build. The PDF of the last build stays.
- At step 4, the build has failed, since LaTeX stopped at an error. reqman shows the error, and leads the author to the artifact or the section that holds it. The PDF of the last build stays. The author mends the text, and requests another build.
- The author works on another machine, in an editor that its user shares ([HLR-TENANT.REMOTE-01](../HLR/TENANT.REMOTE.md)). They build the PDF as on their own machine. Somebody who may only read the specification is offered no build, but sees that one is under way, and downloads the PDF that it gives.

**Outcome:** the author has the document that the current sources make, and has turned to no other program for it.
