---
version: 4
status: draft
title: Taking over a LaTeX specification
relationships:
  verify:
  - UC-INTEROP.IMPORT-03
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** a repository with a specification written with `reqman.sty`, its file of external links, source code with markers, a body and a section that each use a macro of the specification's own, a relationship that the default rules do not allow, and the predecessor's tracing report.

**Steps:**

1. Main flow, step 1: open the repository. Expect the specification's types, sections and artifacts with all their attributes, the links of its file of external links and of its markers, and no file changed.
2. Main flow, step 2: expect each use of the macro reported, with its artifact or section, its place and what readers see in its stead, and its original text still there.
3. Main flow, step 3: request the checks. Expect the unmet obligations, unaccounted artifacts and orphans of the tracing report.
4. Main flow, step 4: expect the relationship reported. Allow its roles in the project's rules, and expect it reported no longer.
5. Main flow, steps 5 and 6: edit an artifact. Expect the difference of the repository to hold the lines of the edit alone, and the predecessor's toolchain to build the document.
6. First alternative flow: open the repository with an environment that does not end. Expect the file and the line named. Correct it, and expect the specification displayed.
7. Second alternative flow: with an unsaved edit in a client, change another artifact with a text editor. Expect the client to display the change, and to keep the edit.
