---
version: 3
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

**Setup:** a specification written with `reqman.sty`, with its file of external links, source code with markers, a body and a section that each use a macro of the specification's own, and the predecessor's tracing report.

**Steps:**

1. Main flow, steps 1 and 2: import the specification. Expect its types, sections and artifacts with all their attributes, the links of its file of external links and of its markers, and its LaTeX sources unchanged.
2. Main flow, step 3: expect each use of the macro reported, with its artifact or section, its place and what readers see in its stead, and its original text still there.
3. Main flow, step 4: request the checks. Expect the unmet obligations, unaccounted artifacts and orphans of the tracing report.
4. Main flow, step 5: write the two passages again in reqman's text format, in a change set. Expect it accepted, and nothing reported in the body or the section.
