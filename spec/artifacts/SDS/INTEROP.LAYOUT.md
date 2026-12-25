---
version: 3
status: draft
title: Files of a specification
relationships:
  satisfy:
  - ADR-INTEROP.FORMAT-03
  - ADR-ARCH.STORAGE-03
  - ADR-MODEL.RECORDS-01
  - ADR-MODEL.PARAMETERS-02
  - ADR-FORMAL.LANGUAGES-02
  trace:
  - SDS-INTEROP.PROJECTFILE-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A specification is a LaTeX document in a directory of a repository, with a project file ([ADR-INTEROP.FORMAT-03](../ADR/INTEROP.FORMAT.md)). Its files are laid out as follows.

**Elements:**

- `NAME.tex`: the main file. Its preamble loads `reqman.sty` and the packages and macros of the document. It declares each artifact type with `reqmantype`: its prefix, stereotype, description and terminal mark. Then it opens the chapters in their order, each with its text or with the input of its file. That of a new project comes from a template of the release.
- `NAME-CHAPTER.tex`: the files that the main file takes in, by convention one per chapter. Each holds headings, prose and artifacts in the order in which they are read.
- Artifacts: each is a `requirement` environment, whose arguments are its identifier, its status, the stereotype that it states, if any, and its title. A renamed artifact keeps its former keys in a line of comment right under the header ([ADR-EDIT.RENAME-01](../ADR/EDIT.RENAME.md)). Its body follows, and then its statements, each a macro: `deriveReqt`, `refine`, `satisfy`, `verify`, `trace`, `copies` or `conflictsWith`, with the target's identifier; `reqcover`, with a kind and a type prefix; `reqexpect`, with a kind, an identifier and a note; and `reqterminal`, with a reason.
- Statements that come with the releases that need them: `reqinterface`, the interface mark; `reqrange`, with a parameter's name and an interval in its unit, such as `[0, 50)` ([ADR-MODEL.PARAMETERS-02](../ADR/MODEL.PARAMETERS.md)); and, for a formal model or proof, `reqfile` with a formal file, `reqproves` with a crate and a module, and `reqaxiom` with the axiom that the artifact states ([ADR-FORMAL.LANGUAGES-02](../ADR/FORMAL.LANGUAGES.md)).
- In a body: `reqref`, with an identifier, refers to an artifact, and `reqparam`, with a name, to a parameter. The environment `reqcode` holds a source-code excerpt, whose line breaks and indentation it keeps.
- `reqman.sty`: the package, which each release of reqman publishes. A copy stands where LaTeX finds it when it builds the document.
- `NAME-externals.csv`: the links between an artifact and what the repository does not hold, such as a standard, one per row, each with its two ends, its kind, its address and the words that show it.
- `reqman.toml`: the project file ([SDS-INTEROP.PROJECTFILE-02](INTEROP.PROJECTFILE.md)), in the directory of the main file or in one above it.
- `formal/PREFIX/SUBID/`: the formal files of a model or a proof, beside the project file ([ADR-FORMAL.LANGUAGES-02](../ADR/FORMAL.LANGUAGES.md)).
- `records/KIND/ID.yaml`: one file per record, in the directory of its kind, beside the project file ([ADR-MODEL.RECORDS-01](../ADR/MODEL.RECORDS.md)). Its identifier is a ULID, made of the time of writing and 80 random bits, so that records written on two branches never share a name, and their names sort by time.

**Invariants:**

- The project file and records are validated against schemas that each release of reqman publishes; a key that a schema does not know is a breach.
- Writing an edit replaces only the passages that state what it changes ([FDS-EDIT.INPLACE-04](../FDS/EDIT.INPLACE.md)), and the rest of the files keeps its bytes ([FRE-INTEROP.STABLE-01](../FRE/INTEROP.STABLE.md)).
- What a build writes goes to a directory of its own, which version control leaves out.
- A change that alters or removes a record's file breaches a default rule, blocking by default: records are only added.
