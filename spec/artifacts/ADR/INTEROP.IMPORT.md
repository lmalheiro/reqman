---
version: 2
status: draft
title: Import parses reqman.sty sources
relationships:
  satisfy:
  - FRE-INTEROP.IMPORTLINKS-01
  - FRE-INTEROP.IMPORTSAME-02
  - FRE-INTEROP.LOSSLOCATE-02
  - FRE-INTEROP.LOSSORIGINAL-02
  trace:
  - ADR-INTEROP.FORMAT-01
coverage:
  satisfy:
  - FDS
---

**Decision:** reqman imports a specification written with `reqman.sty` by parsing its LaTeX sources, without running TeX.

- From the main file, it follows the inputs of the chapters to the narrative sections and their order. It takes the type declarations as the project's types, and each requirement environment as an artifact, with its identifier, status, stereotype, title, relationships and obligations.
- It converts each body to Markdown with the mapping that the predecessor's post-processor already uses for its JSON export and its HTML copy, extended where reqman's format can hold more, such as tables and mathematics.
- It keeps each construct that the mapping cannot express, with its original text, in a fenced block marked as LaTeX, within the body or the narrative section ([FRE-INTEROP.LOSSORIGINAL-02](../FRE/INTEROP.LOSSORIGINAL.md)), and reports it with its artifact or section, its place there, and what reqman kept in its stead ([FRE-INTEROP.LOSSLOCATE-02](../FRE/INTEROP.LOSSLOCATE.md)).
- It imports the links of the predecessor's hand-written file of external links, and those that the implementation markers in the source code declare ([FRE-INTEROP.IMPORTLINKS-01](../FRE/INTEROP.IMPORTLINKS.md)).
- It compares its checks with the predecessor's JSON export of the same specification, and reports where the unmet obligations, the unaccounted artifacts and the orphans differ, beyond the differences that the High-Level Refinement makes ([FRE-INTEROP.IMPORTSAME-02](../FRE/INTEROP.IMPORTSAME.md)).

**Context:** [HLR-INTEROP.IMPORT-01](../HLR/INTEROP.IMPORT.md) and [HLR-INTEROP.LOSSES-02](../HLR/INTEROP.LOSSES.md). This specification is the first to be imported, by the bootstrap release ([UC-SCOPE.BOOTSTRAP-02](../UC/SCOPE.BOOTSTRAP.md)).

**Alternatives:**

- Importing the predecessor's JSON export: its bodies are Markdown already, but it holds no narrative sections, and its conversion drops unknown constructs, only logging them.
- Running TeX with a version of `reqman.sty` that writes the model: macros expanded exactly, but a TeX installation, and the bodies still to convert.

**Consequences:** prose outside artifacts converts with the same mapping. Figures drawn in TikZ are kept as original text, and reported.
