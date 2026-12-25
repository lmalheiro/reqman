---
version: 1
status: draft
title: The sample of a new specification
relationships:
  verify:
  - UC-EDIT.SAMPLE-01
  - FRE-EDIT.SAMPLETYPES-01
  - FRE-EDIT.SAMPLEDRAW-01
  - FRE-EDIT.SAMPLEMODEL-01
  - FRE-EDIT.SAMPLECLEAN-01
  - FDS-EDIT.SAMPLE-01
coverage:
  satisfy:
  - IMP
---

**Method:** automated tests of the editor's program; build with `latexmk`; client, on Debian 13 and on Windows 11.

**Setup:** an empty directory, on a machine with LaTeX, Python with Jinja2, and Graphviz.

**Steps:**

1. Start a specification in the directory. Expect a file for each of the seven chapters, `latexmkrc` and the post-processor beside the main file; and an artifact of each type that the main file declares but the implementation, each related to the others as the introduction's table of relationships says ([FRE-EDIT.SAMPLETYPES-01](../FRE/EDIT.SAMPLETYPES.md)).
2. Import the specification, and check it. Expect no breach, and no unmet obligation but those to code ([FRE-EDIT.SAMPLECLEAN-01](../FRE/EDIT.SAMPLECLEAN.md)).
3. Open it in the client. Expect in the introduction the sections The Refinement Model and Conventions ([FRE-EDIT.SAMPLEMODEL-01](../FRE/EDIT.SAMPLEMODEL.md)). Expect drawn the class diagram, the sequence diagram with its asynchronous call, the diagram of the domain, the local diagram and the diagrams of the chapter As Built ([FRE-EDIT.SAMPLEDRAW-01](../FRE/EDIT.SAMPLEDRAW.md)).
4. Build the document with `latexmk` in the directory `docs`. Expect no error, and the PDF to hold each of those diagrams. Build it with `pdflatex` alone. Expect no error ([FDS-EDIT.SAMPLE-01](../FDS/EDIT.SAMPLE.md)).
5. Search reqman's code, outside `docs`, for the identifiers of the sample. Expect none ([FDS-EDIT.SAMPLE-01](../FDS/EDIT.SAMPLE.md)).
