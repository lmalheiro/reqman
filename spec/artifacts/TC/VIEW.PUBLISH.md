---
version: 2
status: draft
title: Publishing a specification
relationships:
  verify:
  - UC-VIEW.PUBLISH-02
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** the sample project, with a release.

**Steps:**

1. Main flow, steps 1 and 2: publish the current state. Expect a PDF and an HTML document, each holding the sections and artifacts in the project's order, each artifact with its obligations and a diagram of its relationships, followed by the reports of unmet obligations, unaccounted artifacts and breaches of the relationship rules.
2. Main flow, step 3: expect each document to name the state it holds, and a reference from one artifact to another to lead, in each, to the other artifact.
3. Alternative flow at step 1: publish the release. Expect the documents to name the release.
