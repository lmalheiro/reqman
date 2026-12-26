---
version: 3
status: draft
title: Downloading the PDF
relationships:
  satisfy:
  - ADR-VIEW.DOWNLOAD-03
  trace:
  - SDS-VIEW.WORKSPACE-06
  - FDS-INTEROP.NOTICE-01
  - FDS-TENANT.ENTRY-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The page of a client on a workstation offers the PDF that LaTeX left beside the main file, and fetches it when its user asks for it ([ADR-VIEW.DOWNLOAD-03](../ADR/VIEW.DOWNLOAD.md)).

**Steps:**

1. The PDF is the file beside the main one that has its name, with the ending `.pdf`. The service looks at it whenever the page loads the index or asks whether the files have changed ([FDS-INTEROP.NOTICE-01](INTEROP.NOTICE.md)), and answers with its name, the time at which it was last written, and its state. The state is unfinished if the file does not begin as a PDF does, or if its last 1024 bytes lack the mark with which a PDF ends. It is behind if a file from which the service read the specification was written after the PDF, and otherwise current.
2. The menu of the project, in the bar at the top, holds an item that downloads the PDF ([FDS-EDIT.SWITCH-02](EDIT.SWITCH.md)), and the foot of the list on the left, in each of its tabs and during a search, its state. The words in both give the day and the time at which the PDF was built, by the clock of the reader's machine, and say so if the files are newer ([FRE-VIEW.PDFAGE-01](../FRE/VIEW.PDFAGE.md)).
3. When the user selects the item, the page requests the PDF. The request names no file. The service reads the PDF, looks again whether it is whole, and answers with its bytes ([FRE-VIEW.PDFSENT-01](../FRE/VIEW.PDFSENT.md)). It goes on answering other requests meanwhile.
4. The page has the browser save what came, under the name of the file. If that takes a while, the words at the foot of the list say that the PDF is on its way.

**Failures:** while there is no PDF, or an unfinished one, the item is disabled, and the words in it and at the foot of the list say which ([FRE-VIEW.PDFNONE-01](../FRE/VIEW.PDFNONE.md)). If that is found only at the request, the service refuses it with the same reason, which the page shows.

**Invariants:**

- To look at the PDF, and to send it, the service runs no program, and writes nothing. Only a build that a user requests replaces the PDF ([FDS-VIEW.BUILD-01](VIEW.BUILD.md)).
- It follows no link that leads out of the directory of the main file ([REQ-TENANT.REACH-01](../REQ/TENANT.REACH.md)).
- A PDF that comes, changes or goes does not raise the revision of the specification.
- The request carries the key of the service, or the session, as every other one does, so no address that the browser keeps holds either.
