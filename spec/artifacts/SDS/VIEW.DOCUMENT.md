---
version: 1
status: draft
title: Structure of a published document
relationships:
  satisfy:
  - ADR-VIEW.PUBLISH-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A published document is one HTML file, from which the PDF is printed ([ADR-VIEW.PUBLISH-01](../ADR/VIEW.PUBLISH.md)). Its parts are these.

**Elements:**

- A title page that names the project and the state published, a release's label or a position of the log, or, in the bootstrap release, a commit, with its date ([FRE-VIEW.DOCSTATE-01](../FRE/VIEW.DOCSTATE.md)).
- A table of contents, then the narrative sections in their order, with each artifact where its section places it.
- For each artifact, an element whose anchor is its identifier, holding its identifier, title, type, stereotype and status; its body; its relationships; its coverage obligations, each marked as met or not; and a diagram of its relationships as SVG ([FRE-VIEW.DOCDIAGRAM-01](../FRE/VIEW.DOCDIAGRAM.md)). A test case's element also holds its latest result, with the revision and the time of its run ([FRE-TEST.DOCRESULTS-01](../FRE/TEST.DOCRESULTS.md)).
- Each reference to an artifact, in a body, a relationship or a list, as a link to that artifact's anchor ([FRE-VIEW.DOCLINKS-01](../FRE/VIEW.DOCLINKS.md)).
- Mathematics and diagrams as inline SVG; a style sheet for screens, and one for paged media, which sets the page size, the breaks before chapters, the page numbers, and the document's name at the head of each page.

**Invariants:** the file needs nothing beside it to display: its scripts are removed once they have run, and its images and fonts are embedded in it.
