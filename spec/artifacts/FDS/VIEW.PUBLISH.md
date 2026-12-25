---
version: 3
status: draft
title: Publishing a document
relationships:
  satisfy:
  - ADR-VIEW.PUBLISH-03
  trace:
  - SDS-VIEW.DOCUMENT-03
  - FDS-VIEW.PICTURE-03
  - FDS-VIEW.FORMULA-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Publishing runs as a job ([FDS-ARCH.JOBQUEUE-01](ARCH.JOBQUEUE.md)), which has LaTeX set the PDF from the sources, and renders the HTML from the same state ([ADR-VIEW.PUBLISH-03](../ADR/VIEW.PUBLISH.md)).

**Steps:**

1. Read the state that the user chose, the current state or a release at its tag, and copy its sources to a directory made for the job.
2. Write there, as LaTeX, what the package takes in: the name and the date of the state, each artifact's obligations, marked as met or not, the diagrams of the relationships, laid out by `reqman-layout`, each test case's latest result, and the reports of the checks.
3. Run LaTeX on the main file, confined as [FDS-VIEW.PICTURE-03](VIEW.PICTURE.md) confines it, and again while the files that it reads back change. This is the published PDF, with an outline of its chapters and sections.
4. Render, with the core library, the HTML of [SDS-VIEW.DOCUMENT-03](../SDS/VIEW.DOCUMENT.md): each body and each section's prose, with their formulas set as MathML ([FDS-VIEW.FORMULA-01](VIEW.FORMULA.md)), each reference as a link to its anchor, each artifact's relationships laid out by `reqman-layout` and drawn as SVG, and each test case's latest result. Have LaTeX draw each diagram and each construct outside the text format, such as a formula that the core library does not know ([FDS-VIEW.PICTURE-03](VIEW.PICTURE.md)).

**Failures:** if LaTeX stops at an error, the job fails, and names the error with its file and line.

**Invariants:** both documents come from one state and one copy of its sources, and LaTeX draws in the HTML what reqman does not render itself, so that no passage of the sources is missing from either ([FRE-VIEW.DOCSAME-01](../FRE/VIEW.DOCSAME.md)).
