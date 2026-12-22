---
version: 3
status: draft
title: Content of a published document
relationships:
  verify:
  - FRE-VIEW.DOCSTATE-01
  - FRE-VIEW.DOCLINKS-01
  - FRE-VIEW.DOCDIAGRAM-01
  - FRE-VIEW.DOCSAME-01
  - SDS-VIEW.DOCUMENT-03
  - FDS-VIEW.PUBLISH-03
coverage:
  satisfy:
  - IMP
---

**Method:** API; inspection, with scripted steps, of the documents.

**Steps:**

1. Publish a release, then the current state. Expect each document's title page to name the release by its label, or the state by its position in the log, and, in the bootstrap release, by its commit and date ([FRE-VIEW.DOCSTATE-01](../FRE/VIEW.DOCSTATE.md)).
2. Follow each reference to an artifact in the PDF and in the HTML. Expect each to lead to that artifact ([FRE-VIEW.DOCLINKS-01](../FRE/VIEW.DOCLINKS.md)).
3. Expect each artifact with its obligations, each marked as met or not, and a diagram of its relationships, in the HTML as SVG ([FRE-VIEW.DOCDIAGRAM-01](../FRE/VIEW.DOCDIAGRAM.md), [SDS-VIEW.DOCUMENT-03](../SDS/VIEW.DOCUMENT.md)).
4. Extract the text, figures and tables of the PDF and of the HTML. Expect them the same ([FRE-VIEW.DOCSAME-01](../FRE/VIEW.DOCSAME.md)).
5. Open the HTML alone, without a network. Expect it displayed in full, with no script, and with its images and fonts embedded ([SDS-VIEW.DOCUMENT-03](../SDS/VIEW.DOCUMENT.md)).
6. Publish with the network of the job watched. Expect no request, each formula set and each diagram drawn, and an outline of the chapters and sections in the PDF ([FDS-VIEW.PUBLISH-03](../FDS/VIEW.PUBLISH.md)).
7. Write a macro that nothing defines into a body, by hand, and publish. Expect the job failed, with LaTeX's error, its file and its line ([FDS-VIEW.PUBLISH-03](../FDS/VIEW.PUBLISH.md)).
