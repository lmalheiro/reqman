---
version: 3
status: draft
title: PDF of the last build offered
relationships:
  satisfy:
  - FRE-VIEW.PDFSENT-01
  - FRE-VIEW.PDFAGE-01
  - FRE-VIEW.PDFNONE-01
  trace:
  - ADR-VIEW.BUILD-01
  - ADR-VIEW.PUBLISH-03
  - ADR-VIEW.WORKSPACE-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** on a workstation, a client offers the PDF that LaTeX last left beside the main file of the specification, whoever had LaTeX build it.

- The user requests a build from reqman ([ADR-VIEW.BUILD-01](VIEW.BUILD.md)), runs the project's own, or has their editor for LaTeX run that after each change. reqman looks for what a build leaves whenever it looks for changed files.
- The times of the files tell when the PDF was built, and whether a source is newer ([FRE-VIEW.PDFAGE-01](../FRE/VIEW.PDFAGE.md)). The mark with which a PDF ends tells whether LaTeX has finished it ([FRE-VIEW.PDFNONE-01](../FRE/VIEW.PDFNONE.md)).
- The page fetches the PDF as it fetches everything else, and has the browser save it. The offer stands in the menu of the project, in the bar at the top ([ADR-EDIT.SWITCH-02](EDIT.SWITCH.md)), and the state of the PDF under the list on the left, whatever that shows.

**Context:** [HLR-VIEW.DOWNLOAD-01](../HLR/VIEW.DOWNLOAD.md). A build takes several passes of LaTeX, and minutes for a large specification. Many projects have one of their own, with a build file and with programs such as the predecessor's post-processor, which their authors run without reqman, too. Publishing as [ADR-VIEW.PUBLISH-03](VIEW.PUBLISH.md) decides is not there yet.

**Alternatives:**

- A build at each download: the PDF would always be as new as the sources, but the reader would wait for minutes, also for a document that they have downloaded before.
- The PDFs of reqman's own builds alone: each would be known to come from the sources in the client, but a project whose own build does more than reqman's would have no PDF to offer.
- A plain link to the PDF: nothing for the page to do, but a link sends no header, so its address would have to hold the key of the service, which the browser would keep in its history and in its list of downloads.
- The page printed by the browser: no PDF to look for, but a page displays one artifact or one section at a time.

**Consequences:** a reader may be given a PDF that is older than what they read, and is told so. The times of the files are all that is compared. Git writes a source again when it changes branches, for instance, and the PDF then passes for older than it is; a source that is put back with an earlier time goes unnoticed. Once reqman publishes documents itself, the offer can lead to those.
