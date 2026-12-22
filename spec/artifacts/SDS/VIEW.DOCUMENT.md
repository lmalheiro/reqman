---
version: 3
status: draft
title: Structure of a published document
relationships:
  satisfy:
  - ADR-VIEW.PUBLISH-03
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A published document is a PDF, which LaTeX sets, and one HTML file, which reqman renders from the same state ([ADR-VIEW.PUBLISH-03](../ADR/VIEW.PUBLISH.md)). Each has these parts, and the HTML the last one besides.

**Elements:**

- A title page that names the project and the state published, a release's label or a position of the log, or, in the bootstrap release, a commit, with its date ([FRE-VIEW.DOCSTATE-01](../FRE/VIEW.DOCSTATE.md)).
- A table of contents, then the narrative sections in their order, with each artifact where its section places it.
- For each artifact, an element whose anchor is its identifier, holding its identifier, title, type, stereotype and status; its body; its relationships; its coverage obligations, each marked as met or not; and a diagram of its relationships ([FRE-VIEW.DOCDIAGRAM-01](../FRE/VIEW.DOCDIAGRAM.md)). A test case's element also holds its latest result, with the revision and the time of its run ([FRE-TEST.DOCRESULTS-01](../FRE/TEST.DOCRESULTS.md)).
- Each reference to an artifact, in a body, a relationship or a list, as a link to that artifact's anchor ([FRE-VIEW.DOCLINKS-01](../FRE/VIEW.DOCLINKS.md)).
- In the HTML, formulas as MathML ([FDS-VIEW.FORMULA-01](../FDS/VIEW.FORMULA.md)), diagrams and what reqman does not render as inline SVG, and a style sheet. The pages of the PDF are laid out by the document's own preamble.

**Invariants:** the HTML file needs nothing beside it to display: it holds no script, and its images and fonts are embedded in it.
