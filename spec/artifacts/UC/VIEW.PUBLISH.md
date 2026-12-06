---
version: 2
status: draft
title: Publish a specification
relationships:
  refine:
  - HLR-VIEW.DOCUMENT-01
coverage:
  verify:
  - TC
---

A user publishes a specification as a document, for readers who do not use a client.

**Actor:** a maintainer, a human user.

**Main flow:**

1. The maintainer requests the publication of the specification's current state.
2. reqman publishes the document in PDF and in HTML: the narrative sections and artifacts in the project's order, each artifact with its coverage obligations and a diagram of its relationships, then the reports of unmet obligations, unaccounted artifacts and breaches of the relationship rules.
3. The maintainer checks that the document names the state it holds, and follows a reference from one artifact to another, in both formats.
4. The maintainer sends the document to its readers, a customer for instance.

**Alternative flows:**

- At step 1, the maintainer selects a release of the specification instead. The document names the release.

**Outcome:** the readers have the specification, in PDF or in HTML as they prefer, with the same content in both.
