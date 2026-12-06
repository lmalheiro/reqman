---
version: 1
status: draft
title: Content of a published document
relationships:
  verify:
  - FRE-VIEW.DOCSTATE-01
  - FRE-VIEW.DOCLINKS-01
  - FRE-VIEW.DOCDIAGRAM-01
  - FRE-VIEW.DOCSAME-01
  - SDS-VIEW.DOCUMENT-01
  - FDS-VIEW.PUBLISH-01
coverage:
  satisfy:
  - IMP
---

**Method:** API; inspection, with scripted steps, of the documents.

**Steps:**

1. Publish a release, then the current state. Expect each document's title page to name the release by its label, or the state by its position in the log, and, in the bootstrap release, by its commit and date ([FRE-VIEW.DOCSTATE-01](../FRE/VIEW.DOCSTATE.md)).
2. Follow each reference to an artifact in the PDF and in the HTML. Expect each to lead to that artifact ([FRE-VIEW.DOCLINKS-01](../FRE/VIEW.DOCLINKS.md)).
3. Expect each artifact with its obligations, each marked as met or not, and a diagram of its relationships, as SVG ([FRE-VIEW.DOCDIAGRAM-01](../FRE/VIEW.DOCDIAGRAM.md), [SDS-VIEW.DOCUMENT-01](../SDS/VIEW.DOCUMENT.md)).
4. Extract the text, figures and tables of the PDF and of the HTML. Expect them the same ([FRE-VIEW.DOCSAME-01](../FRE/VIEW.DOCSAME.md)).
5. Open the HTML alone, without a network. Expect it displayed in full, with no script, and with its images and fonts embedded ([SDS-VIEW.DOCUMENT-01](../SDS/VIEW.DOCUMENT.md)).
6. Publish with the network of the job's browser watched. Expect no request beyond the local file, every formula and diagram drawn, and an outline of the chapters and sections in the PDF ([FDS-VIEW.PUBLISH-01](../FDS/VIEW.PUBLISH.md)).
