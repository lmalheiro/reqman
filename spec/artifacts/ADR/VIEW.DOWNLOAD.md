---
version: 2
status: draft
title: PDF of the last build offered
relationships:
  satisfy:
  - FRE-VIEW.PDFSENT-01
  - FRE-VIEW.PDFAGE-01
  - FRE-VIEW.PDFNONE-01
  trace:
  - ADR-VIEW.PUBLISH-03
  - ADR-VIEW.WORKSPACE-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** on a workstation, a client offers the PDF that LaTeX last left beside the main file of the specification. reqman builds none for it.

- The build stays the user's. They run it themselves, or have their editor for LaTeX run it after each change. reqman looks for what it leaves whenever it looks for changed files.
- The times of the files tell when the PDF was built, and whether a source is newer ([FRE-VIEW.PDFAGE-01](../FRE/VIEW.PDFAGE.md)). The mark with which a PDF ends tells whether LaTeX has finished it ([FRE-VIEW.PDFNONE-01](../FRE/VIEW.PDFNONE.md)).
- The page fetches the PDF as it fetches everything else, and has the browser save it. The offer stands in the menu of the project, in the bar at the top ([ADR-EDIT.SWITCH-01](EDIT.SWITCH.md)), and the state of the PDF under the list on the left, whatever that shows.

**Context:** [HLR-VIEW.DOWNLOAD-01](../HLR/VIEW.DOWNLOAD.md). A project builds its PDF with a build file and with programs of its own, such as the predecessor's post-processor, in several passes, which take minutes for a large specification. Publishing as [ADR-VIEW.PUBLISH-03](VIEW.PUBLISH.md) decides, with a package of reqman's own and with LaTeX confined, is not there yet.

**Alternatives:**

- A build at each download: the PDF would always be as new as the sources, but reqman would run the programs that come with a specification because somebody reads it, outside the sandbox of [REQ-INTEROP.SANDBOX-01](../REQ/INTEROP.SANDBOX.md), and the reader would wait for them.
- A build with what draws the pictures, confined and without the project's programs ([FDS-VIEW.PICTURE-02](../FDS/VIEW.PICTURE.md)): safe, but the diagrams and the reports that those programs write would be missing, so the document would differ from the one that the project builds.
- A plain link to the PDF: nothing for the page to do, but a link sends no header, so its address would have to hold the key of the service, which the browser would keep in its history and in its list of downloads.
- The page printed by the browser: no PDF to look for, but a page displays one artifact or one section at a time.

**Consequences:** a reader may be given a PDF that is older than what they read, and is told so. The times of the files are all that is compared. Git writes a source again when it changes branches, for instance, and the PDF then passes for older than it is; a source that is put back with an earlier time goes unnoticed. Once reqman publishes documents itself, the offer can lead to those.
