---
version: 1
status: draft
title: Published specification
coverage:
  refine:
  - UC-VIEW.PUBLISH-02: Show a user publishing a release of a specification for readers without a client, in PDF and in HTML.
  deriveReqt:
  - FRE-VIEW.DOCSTATE-01: "Settle which state is published: the current state of the specification or one of its releases, which the document names."
  - FRE-VIEW.DOCLINKS-01: Make every reference to an artifact in the document lead to that artifact, in both formats.
  - FRE-VIEW.DOCDIAGRAM-01: "Carry over what the predecessor publishes with each artifact: its coverage obligations, met or not, and a diagram of its relationships."
  - FRE-VIEW.DOCDOMAIN-01: Let the text of a document show a domain's artifacts and their relationships, as a client's graph of the domain shows them.
  - FRE-VIEW.DOCSAME-01: Settle that the PDF and the HTML document hold the same content, figures and tables included.
---

WHEN a user requests the publication of a project's specification, reqman shall publish it as a document, in PDF and in HTML, with its narrative sections and artifacts in the order the project gives them, followed by the reports of [HLR-CHECK.COVERAGE-01](CHECK.COVERAGE.md), [HLR-CHECK.UNACCOUNTED-01](CHECK.UNACCOUNTED.md) and [HLR-CHECK.STRUCTURE-01](CHECK.STRUCTURE.md).
