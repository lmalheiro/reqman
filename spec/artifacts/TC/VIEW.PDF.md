---
version: 2
status: draft
title: PDF found, dated and sent
relationships:
  verify:
  - FRE-VIEW.PDFSENT-01
  - FRE-VIEW.PDFAGE-01
  - FRE-VIEW.PDFNONE-01
  - FDS-VIEW.DOWNLOAD-02
coverage:
  satisfy:
  - IMP
---

**Method:** API; client, in windows 1600 and 320 pixels wide, for the last step.

**Setup:** a small specification of three files, with no PDF.

**Steps:**

1. Load the index. Expect no PDF in it. Request the PDF. Expect a refusal that says that there is none ([FRE-VIEW.PDFNONE-01](../FRE/VIEW.PDFNONE.md)).
2. Put beside the main file, under the name of its PDF, an empty file, the beginning of a PDF, and a file that only ends as one does. Expect each unfinished, and a request for it refused with that reason ([FRE-VIEW.PDFNONE-01](../FRE/VIEW.PDFNONE.md)).
3. Put a whole PDF there, written after the sources. Expect its name, its time, and that it is current ([FRE-VIEW.PDFAGE-01](../FRE/VIEW.PDFAGE.md)). Request it. Expect its bytes ([FRE-VIEW.PDFSENT-01](../FRE/VIEW.PDFSENT.md)).
4. Save an edit, write the PDF again, and alter a source with another program. Expect the PDF behind, current and behind, in turn ([FRE-VIEW.PDFAGE-01](../FRE/VIEW.PDFAGE.md)). Alter the project file and a file of code. Expect no difference ([FDS-VIEW.DOWNLOAD-02](../FDS/VIEW.DOWNLOAD.md)).
5. Write the PDF once more, and take it away. Expect the revision of the specification unchanged ([FDS-VIEW.DOWNLOAD-02](../FDS/VIEW.DOWNLOAD.md)).
6. Request the PDF of a shared specification without a session, and as a reader. Expect a refusal, and the PDF ([FRE-VIEW.PDFSENT-01](../FRE/VIEW.PDFSENT.md)). Put a link in its place, to a PDF outside the main file's directory, and then to one below it. Expect none, and then the PDF ([FDS-VIEW.DOWNLOAD-02](../FDS/VIEW.DOWNLOAD.md)).
7. In a client, turn to each tab of the list, and search. Expect the state of the PDF in view each time, with its day and time, and no part of the page wider than the window ([SDS-VIEW.WORKSPACE-05](../SDS/VIEW.WORKSPACE.md)). Download the PDF from the menu of the project. Expect no key in the addresses that the browser keeps ([FDS-VIEW.DOWNLOAD-02](../FDS/VIEW.DOWNLOAD.md)).
