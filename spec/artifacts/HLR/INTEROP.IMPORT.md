---
version: 1
status: draft
title: Import of reqman.sty specs
coverage:
  refine:
  - UC-INTEROP.IMPORT-03: Show a project's maintainer importing a specification written with reqman.sty, reading the losses reported, and comparing the result with the predecessor's tracing report.
  deriveReqt:
  - FRE-INTEROP.IMPORTLINKS-01: "Import also the links kept outside the document: the hand-written file of external links, and the implementation markers in the source code."
  - FRE-INTEROP.IMPORTSAME-02: "Settle how an import is known to be faithful: reqman's checks of the imported specification report what the predecessor's tracing report reports."
---

reqman shall import a specification written with `reqman.sty`, keeping its artifact-type declarations and narrative sections, and each artifact's identifier, type, stereotype, status, title, relationships and coverage obligations, and its body where reqman's body format can express the body's constructs.

*Rationale:* this is how the bootstrap release takes over this document, and how other projects that use the predecessor toolchain move to reqman. What the import cannot keep, it reports ([HLR-INTEROP.LOSSES-02](INTEROP.LOSSES.md)).
