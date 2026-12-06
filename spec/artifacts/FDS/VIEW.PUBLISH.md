---
version: 1
status: draft
title: Publishing a document
relationships:
  satisfy:
  - ADR-VIEW.PUBLISH-01
  trace:
  - SDS-VIEW.DOCUMENT-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Publishing runs as a job ([FDS-ARCH.JOBQUEUE-01](ARCH.JOBQUEUE.md)), which renders one HTML document and prints it to PDF ([ADR-VIEW.PUBLISH-01](../ADR/VIEW.PUBLISH.md)).

**Steps:**

1. Read the state that the user chose: the current state, or a release at its tag.
2. Render, with the core library, the document of [SDS-VIEW.DOCUMENT-01](../SDS/VIEW.DOCUMENT.md): each body from its Markdown, each reference as a link to its anchor, each artifact's relationships laid out by `reqman-layout` and drawn as SVG, and each test case's latest result.
3. Open the HTML in a headless Chromium, from a local file, with the MathJax and the Mermaid that reqman ships and no access to the network, and wait until both report that they have drawn every formula and diagram.
4. Save the page as it then stands, without its scripts: this is the published HTML.
5. Print the same page to PDF, through the style sheet for paged media, with an outline of its chapters and sections.

**Invariants:** the HTML and the PDF come from one page in one browser, so they hold the same content ([FRE-VIEW.DOCSAME-01](../FRE/VIEW.DOCSAME.md)).
