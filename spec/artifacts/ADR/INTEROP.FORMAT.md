---
version: 1
status: draft
title: Markdown files, YAML front matter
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
---

**Decision:** a specification is a directory of text files: one Markdown file per artifact, one per narrative section, and a project file, `reqman.toml`, that declares the artifact types and their roles, the rules adopted, the parameters and the dependencies.

- An artifact's file is named after its type and SUBID, without the version, so that it keeps its name from one version to the next. YAML front matter holds the version, status, stereotype, title, relationships, coverage obligations, interface mark and parameter ranges.
- The body follows in CommonMark, with GitHub's tables, mathematics in LaTeX notation between dollar signs, and diagrams in fenced Mermaid blocks. A reference to an artifact is a Markdown link whose text is the artifact's identifier and whose target is its file.
- A section's file holds its title, its prose, and the ordered list of its artifacts and subsections. Each artifact is listed in exactly one section. Artifact files sit in one directory per type, whatever their section, so that moving an artifact to another section alters only the two sections' files.

**Context:** [HLR-INTEROP.VCS-01](../HLR/INTEROP.VCS.md) asks that a change to one artifact alter only that artifact's lines, and the files must stay editable in a text editor ([FRE-INTEROP.EDITABLE-01](../FRE/INTEROP.EDITABLE.md)). Bodies hold rich content ([HLR-EDIT.RICH-01](../HLR/EDIT.RICH.md)). [The requirements-as-code appendix](../../sections/requirements-as-code.md) surveys the candidate formats.

**Alternatives:**

- The reqman.sty LaTeX format: rich, and the predecessor's, but heavy to read for agents and reviewers, unrendered by code hosts, and read as intended only after a TeX build.
- A purpose-built language: the exact model, checked by a grammar, but no editor, renderer or reviewer knows it.
- YAML or TOML files alone: structured attributes, but long prose in strings reads poorly.
- reStructuredText with directives: rich and extensible, but less familiar to agents and developers, and code hosts render little of it.
- One file per section holding its artifacts: fewer files, but moving an artifact and editing another touch the same file.

**Consequences:**

- GitHub renders the bodies, their mathematics and their diagrams in review, and shows front matter as a table; GitLab renders most of them.
- Mathematics is rendered with MathJax, which covers what LaTeX's amsmath writes ([FRE-EDIT.MATH-01](../FRE/EDIT.MATH.md)); Mermaid covers sequence, state machine and class diagrams, and flowcharts ([FRE-EDIT.DIAGRAM-01](../FRE/EDIT.DIAGRAM.md)).
- Front matter is validated against a schema, so that YAML's implicit typing cannot turn a status into something else.
- reqman writes files deterministically, keeping the order of keys and the lines as authored, so that an artifact it does not alter keeps its bytes ([FRE-INTEROP.STABLE-01](../FRE/INTEROP.STABLE.md)).
- Import converts reqman.sty bodies to this Markdown ([ADR-INTEROP.IMPORT-02](INTEROP.IMPORT.md)).
