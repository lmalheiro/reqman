---
version: 3
status: draft
title: PDF by LaTeX, HTML from one state
relationships:
  satisfy:
  - FRE-VIEW.DOCSTATE-01
  - FRE-VIEW.DOCLINKS-01
  - FRE-VIEW.DOCDIAGRAM-01
  - FRE-VIEW.DOCDOMAIN-01
  - FRE-VIEW.DOCSAME-01
  - FRE-TEST.DOCRESULTS-01
  trace:
  - ADR-INTEROP.FORMAT-03
  - ADR-VIEW.GRAPH-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** reqman publishes a specification in two renderings of one state: LaTeX sets the PDF from the sources, and reqman renders the HTML, in which LaTeX draws what reqman does not render itself.

- The user chooses the state to publish, the current state or a release, and the document names it on its first page ([FRE-VIEW.DOCSTATE-01](../FRE/VIEW.DOCSTATE.md)).
- For the PDF, reqman writes as LaTeX what it computes from the specification, such as the diagrams, the coverage tables and the reports, and its package takes them in where the document asks for them. The page is laid out as the document's own preamble says.
- For the HTML, reqman renders the bodies and the prose, and sets their formulas as MathML ([ADR-VIEW.FORMULA-01](VIEW.FORMULA.md)). Diagrams, and any construct outside its text format, such as a formula with a macro of the project's own, become SVG, which LaTeX draws with the same preamble.
- In both, each artifact is followed by its coverage obligations, each marked as met or not, and by a diagram of its relationships, which reqman lays out ([FRE-VIEW.DOCDIAGRAM-01](../FRE/VIEW.DOCDIAGRAM.md)). Each test case shows its latest result, with the revision and the time of the run ([FRE-TEST.DOCRESULTS-01](../FRE/TEST.DOCRESULTS.md)). Each reference to an artifact is a link to it ([FRE-VIEW.DOCLINKS-01](../FRE/VIEW.DOCLINKS.md)).
- A comparison of the two documents' text, figures and tables belongs to reqman's tests ([FRE-VIEW.DOCSAME-01](../FRE/VIEW.DOCSAME.md)).

**Context:** [HLR-VIEW.DOCUMENT-01](../HLR/VIEW.DOCUMENT.md) publishes a specification in PDF and in HTML. The predecessor typesets its PDF with LaTeX and writes its HTML copy with another program, which drops the figures. The stakeholder found reqman's first HTML document poor beside the predecessor's PDF, and its sources are LaTeX ([ADR-INTEROP.FORMAT-03](INTEROP.FORMAT.md)).

**Alternatives:**

- One HTML document that a headless Chromium prints to PDF, the first version of this decision: the same content in both by construction, but page breaks and running heads are a browser's, and the diagrams of the sources would need LaTeX all the same.
- HTML made from the sources by a program such as `make4ht`, which runs LaTeX: each macro expanded, but the package would need a configuration for that program, and the editor's preview a renderer of its own.
- Typst, a typesetting system written in Rust: a PDF directly and quickly, but the LaTeX sources, mathematics and diagrams would be converted into its language.

**Consequences:** publishing needs a TeX installation beside the service, in its container image and on a workstation, and runs as a job. With two renderings, a construct can come out of one and not of the other, which is what the comparison is there to find.
