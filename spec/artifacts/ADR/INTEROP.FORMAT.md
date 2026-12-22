---
version: 3
status: draft
title: LaTeX sources, read without TeX
relationships:
  satisfy:
  - HLR-INTEROP.VCS-01
  - FRE-INTEROP.STABLE-01
  - FRE-INTEROP.EDITABLE-01
  - FRE-EDIT.FORMAT-01
  - FRE-EDIT.MATH-01
  - FRE-EDIT.DIAGRAM-01
  - FRE-MODEL.SECTIONS-01
  - FRE-MODEL.PLACE-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** a specification is a LaTeX document written with the `reqman.sty` package, which reqman publishes, and a project file, `reqman.toml`, which holds what the document does not say: the roles of its types, the rules adopted, the parameters and the dependencies. reqman reads the document's sources as data, without running TeX. LaTeX sets the PDF and draws the diagrams.

- The main file declares the artifact types and takes in the chapters, in their order. Headings, prose and artifacts stand in the files in the order in which a reader meets them.
- An artifact is a `requirement` environment, in the section to which it belongs. The environment's arguments give its identifier, status, stereotype and title, and macros at its end its relationships, coverage obligations, terminal marker, interface mark and parameter ranges. The rest is its body.
- Bodies and prose are LaTeX: emphasis, lists and tables, mathematics in the notation of amsmath, and diagrams in TikZ and the packages built on it. A reference to an artifact is a macro that takes the artifact's identifier.
- reqman knows the macros of its package and a published part of LaTeX, which it renders itself: in HTML for people, and in Markdown for agents. These are its text format. Any other construct stays in its place as written, LaTeX draws it where people read it, and reqman reports it.

**Context:** [HLR-INTEROP.VCS-01](../HLR/INTEROP.VCS.md) asks that a change to one artifact alter only that artifact's lines, and the files must stay editable in a text editor ([FRE-INTEROP.EDITABLE-01](../FRE/INTEROP.EDITABLE.md)). Bodies hold rich content ([HLR-EDIT.RICH-01](../HLR/EDIT.RICH.md)). [The requirements-as-code appendix](../../sections/requirements-as-code.md) surveys the candidate formats. The first version of this decision chose Markdown. The stakeholder has since worked with specifications in LaTeX in reqman's editor, and prefers them for their diagrams, their PDF document and their rendering there.

**Alternatives:**

- Markdown files with YAML front matter, one per artifact: code hosts render them in review, and agents read them as they are. But Mermaid, the diagrams that they render, draws fewer kinds than TikZ and leaves less to the author; a PDF would be a browser's print; and each specification written with `reqman.sty` would have to be converted, its figures drawn again by hand.
- A purpose-built language: the exact model, checked by a grammar, but no editor, renderer or reviewer knows it.
- YAML or TOML files alone: structured attributes, but long prose in strings reads poorly.
- reStructuredText with directives: rich and extensible, but less familiar to agents and developers, and code hosts render little of it.
- LaTeX read by TeX itself, with a package that writes the model as it sets the document: every macro expanded exactly, but each reading would take a build of the document, and none would succeed while one mistake stands.

**Consequences:**

- A specification of the predecessor is in this format already ([ADR-INTEROP.IMPORT-03](INTEROP.IMPORT.md)), and still builds with the predecessor's toolchain.
- Code hosts show LaTeX as source. Who reviews a change there reads the digest that reqman posts ([ADR-COLLAB.DIGEST-01](COLLAB.DIGEST.md)), and agents read Markdown ([ADR-AGENT.CONTEXT-02](AGENT.CONTEXT.md)).
- A PDF, a diagram, or a formula that reqman does not set itself ([ADR-VIEW.FORMULA-01](VIEW.FORMULA.md)), needs a TeX installation where it is made: on a workstation, in continuous integration or in the service. Reading, editing and checking need none.
- One mistake can stop the whole document, so reqman refuses an edit that would make one ([FRE-EDIT.BROKEN-01](../FRE/EDIT.BROKEN.md)).
- TeX is a programming language that can read and write files, so reqman runs it in a sandbox ([REQ-INTEROP.SANDBOX-01](../REQ/INTEROP.SANDBOX.md)).
- reqman does not expand the macros that a document defines itself: agents see only the text that they take.
- The package must grow: it has no macros yet for the interface mark, the parameter ranges, the references to parameters and the formal files, nor an environment for source-code excerpts, which a body cannot hold verbatim ([FRE-EDIT.FORMAT-01](../FRE/EDIT.FORMAT.md)).
