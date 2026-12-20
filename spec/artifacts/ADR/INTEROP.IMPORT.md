---
version: 3
status: draft
title: Import keeps the sources as they are
relationships:
  satisfy:
  - FRE-INTEROP.IMPORTLINKS-01
  - FRE-INTEROP.IMPORTSAME-02
  - FRE-INTEROP.LOSSLOCATE-02
  - FRE-INTEROP.LOSSORIGINAL-02
  trace:
  - ADR-INTEROP.FORMAT-02
coverage:
  satisfy:
  - FDS
---

**Decision:** a specification written with `reqman.sty` is in reqman's own format ([ADR-INTEROP.FORMAT-02](INTEROP.FORMAT.md)). reqman imports it by reading its LaTeX sources as they are, and adds to them only a project file.

- From the main file, it follows the inputs of the chapters to the narrative sections and their order. It takes the type declarations as the project's types, and each requirement environment as an artifact, with its identifier, status, stereotype, title, relationships, obligations and body.
- It leaves each construct that its text format cannot express in its place, with its original text ([FRE-INTEROP.LOSSORIGINAL-02](../FRE/INTEROP.LOSSORIGINAL.md)), and reports it with its artifact or section, its place there, and what readers see in its stead ([FRE-INTEROP.LOSSLOCATE-02](../FRE/INTEROP.LOSSLOCATE.md)).
- It takes the links of the predecessor's hand-written file of external links, and those that the implementation markers in the source code declare ([FRE-INTEROP.IMPORTLINKS-01](../FRE/INTEROP.IMPORTLINKS.md)).
- It compares its checks with the predecessor's JSON export of the same specification, and reports where the unmet obligations, the unaccounted artifacts and the orphans differ, beyond the differences that the High-Level Refinement makes ([FRE-INTEROP.IMPORTSAME-02](../FRE/INTEROP.IMPORTSAME.md)).

**Context:** [HLR-INTEROP.IMPORT-01](../HLR/INTEROP.IMPORT.md) and [HLR-INTEROP.LOSSES-02](../HLR/INTEROP.LOSSES.md). This specification is the first to be imported, by the bootstrap release ([UC-SCOPE.BOOTSTRAP-04](../UC/SCOPE.BOOTSTRAP.md)).

**Alternatives:**

- Converting the sources to another format: what that format cannot express, such as a TikZ figure, would be written again by hand.
- Importing the predecessor's JSON export: its bodies are Markdown already, but it holds no narrative sections, and its conversion drops unknown constructs, only logging them.
- Running TeX with a version of `reqman.sty` that writes the model: rejected for the reading of every specification ([ADR-INTEROP.FORMAT-02](INTEROP.FORMAT.md)).

**Consequences:** an import alters no file, so a project can try reqman and leave it, and go on building its document with the predecessor's toolchain meanwhile.
