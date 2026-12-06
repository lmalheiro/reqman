---
version: 1
status: draft
title: One HTML rendering, printed to PDF
relationships:
  satisfy:
  - FRE-VIEW.DOCSTATE-01
  - FRE-VIEW.DOCLINKS-01
  - FRE-VIEW.DOCDIAGRAM-01
  - FRE-VIEW.DOCSAME-01
  - FRE-TEST.DOCRESULTS-01
  trace:
  - ADR-INTEROP.FORMAT-01
  - ADR-VIEW.GRAPH-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** reqman publishes a specification by rendering one HTML document, which a headless Chromium prints to PDF.

- The user chooses the state to publish, the current state or a release, and the document names it on its first page ([FRE-VIEW.DOCSTATE-01](../FRE/VIEW.DOCSTATE.md)).
- Bodies are rendered from their Markdown; mathematics becomes SVG through MathJax, and diagrams through Mermaid, both run by the browser engine that prints. Each artifact is followed by its coverage obligations, each marked as met or not, and by a diagram of its relationships, which reqman lays out and draws as SVG ([FRE-VIEW.DOCDIAGRAM-01](../FRE/VIEW.DOCDIAGRAM.md)). Each test case shows its latest result, with the revision and the time of the run ([FRE-TEST.DOCRESULTS-01](../FRE/TEST.DOCRESULTS.md)).
- Each reference to an artifact is a link to the artifact's anchor, which the printed PDF keeps ([FRE-VIEW.DOCLINKS-01](../FRE/VIEW.DOCLINKS.md)).
- The PDF is printed from the HTML that is published, so the two hold the same content ([FRE-VIEW.DOCSAME-01](../FRE/VIEW.DOCSAME.md)).

**Context:** [HLR-VIEW.DOCUMENT-01](../HLR/VIEW.DOCUMENT.md) publishes a specification in PDF and in HTML. The predecessor typesets its PDF with LaTeX and writes its HTML copy with another program, which drops the figures.

**Alternatives:**

- LaTeX, as the predecessor: the best typesetting, but a TeX installation, and a second renderer, whose content drifts from that of the HTML.
- Typst, a typesetting system written in Rust: a PDF directly and quickly, but also a second renderer, into whose language Markdown, mathematics and diagrams would be converted.

**Consequences:** publishing needs a Chromium beside the service, in its container image and on a workstation, and runs as a job. Page breaks, running heads and page numbers come from CSS for paged media.
