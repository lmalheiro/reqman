---
version: 2
status: draft
title: Importing a LaTeX specification
relationships:
  verify:
  - UC-INTEROP.IMPORT-02
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** a specification written with `reqman.sty`, with its file of external links, source code with markers, a body and a section each with a TikZ figure, and the predecessor's tracing report.

**Steps:**

1. Main flow, steps 1 and 2: import the specification. Expect its types, sections and artifacts with all their attributes, and the links of its file of external links and of its markers.
2. Main flow, step 3: expect each figure reported, with its artifact or section, its place and what was kept, and its original text kept with the artifact or section.
3. Main flow, step 4: request the checks. Expect the unmet obligations, unaccounted artifacts and orphans of the tracing report.
4. Main flow, step 5: rewrite the figures in reqman's text format in a change set. Expect it accepted, and no block marked as LaTeX left in the body or the section.
