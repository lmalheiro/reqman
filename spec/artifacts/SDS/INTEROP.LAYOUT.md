---
version: 1
status: draft
title: Files of a specification
relationships:
  satisfy:
  - ADR-INTEROP.FORMAT-01
  - ADR-ARCH.STORAGE-02
  - ADR-MODEL.RECORDS-01
  - ADR-MODEL.PARAMETERS-01
  - ADR-FORMAL.LANGUAGES-01
  trace:
  - SDS-INTEROP.PROJECTFILE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A specification is a directory of a repository, which its project file marks ([ADR-INTEROP.FORMAT-01](../ADR/INTEROP.FORMAT.md)). Its files are laid out as follows.

**Elements:**

- `reqman.toml`: the project file ([SDS-INTEROP.PROJECTFILE-01](INTEROP.PROJECTFILE.md)).
- `artifacts/PREFIX/SUBID.md`: one file per artifact, in the directory of its type, such as `artifacts/HLR/SCOPE.RAC.md`. Its front matter holds, in this order, the version, status, stereotype, title, interface mark, relationships, coverage obligations, terminal marker and parameter ranges, and, for a formal model or proof, its formal files, the crates and modules it proves, and the axioms it states. A relationship gives its kind, its target's identifier and an optional note; an obligation gives its kind and either a type prefix, or an identifier with a note. A parameter's range is written as an interval in the parameter's unit, such as `[0, 50)` ([ADR-MODEL.PARAMETERS-01](../ADR/MODEL.PARAMETERS.md)).
- `artifacts/PREFIX/SUBID/`: the formal files of a model or a proof, beside its Markdown file ([ADR-FORMAL.LANGUAGES-01](../ADR/FORMAL.LANGUAGES.md)).
- `sections/NAME.md`: one file per narrative section. Its front matter holds the title, and its body the prose, in which each line that holds only a link to an artifact's file, or to another section's file, places that artifact or subsection. The section `index` is the root, whose subsections are the chapters.
- `records/KIND/ID.yaml`: one file per record, in the directory of its kind ([ADR-MODEL.RECORDS-01](../ADR/MODEL.RECORDS.md)). Its identifier is a ULID, made of the time of writing and 80 random bits, so that records written on two branches never share a name, and their names sort by time.

**Invariants:**

- Front matter, the project file and records are validated against schemas that each release of reqman publishes; a key that a schema does not know is a breach.
- A body refers to an artifact with a link whose text is the artifact's identifier and whose target is the relative path of its file, and to a parameter with a link whose target is `param:NAME`.
- Writing a file replaces only the lines of the values that change; a key that is added takes its place in the order above, and the rest of the file keeps its bytes ([FRE-INTEROP.STABLE-01](../FRE/INTEROP.STABLE.md)).
- A change that alters or removes a record's file breaches a default rule, blocking by default: records are only added.
