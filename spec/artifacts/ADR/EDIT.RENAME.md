---
version: 1
status: draft
title: Former keys in a comment
relationships:
  satisfy:
  - FRE-EDIT.RENAME-01
  - FRE-EDIT.RENAMEREFS-01
  - FRE-MODEL.RENAMED-01
  - FRE-MODEL.FORMERKEY-02
  - FRE-MODEL.FORMERTAKEN-01
  - FRE-MODEL.FORMERFOUND-01
  trace:
  - ADR-EDIT.INPLACE-01
  - ADR-INTEROP.FORMAT-03
  - ADR-MODEL.CORE-03
coverage:
  satisfy:
  - FDS
---

**Decision:** a renamed artifact keeps the keys that it had, the earliest first, in a line of comment right under its header, such as `% formerly FRE-MODEL.KEYFIXED`, and in the copy in Markdown as the list `formerly` of its front matter ([FRE-MODEL.FORMERKEY-02](../FRE/MODEL.FORMERKEY.md)).

- The editor writes the line when an author saves another type or SUBID in the form ([FRE-EDIT.RENAME-01](../FRE/EDIT.RENAME.md)), with the key that the main line knows the artifact by, and every reference follows in the same edit ([FRE-EDIT.RENAMEREFS-01](../FRE/EDIT.RENAMEREFS.md)).
- reqman pairs each artifact of a change set with the one of its base that has its key or, failing that, one of its former keys. It compares their texts with each reference reduced to its target, so that neither the rename nor the references that follow it alter anything ([FRE-MODEL.RENAMED-01](../FRE/MODEL.RENAMED.md)).
- A former key stays its artifact's ([FRE-MODEL.FORMERTAKEN-01](../FRE/MODEL.FORMERTAKEN.md)), and leads to it wherever a user names it ([FRE-MODEL.FORMERFOUND-01](../FRE/MODEL.FORMERFOUND.md)).

**Context:** [HLR-EDIT.RENAME-01](../HLR/EDIT.RENAME.md). The LaTeX sources are the master ([ADR-INTEROP.FORMAT-03](INTEROP.FORMAT.md)), and other projects build their documents with copies of `reqman.sty` of their own. Git tells a renamed file only by the likeness of its contents, and a LaTeX file holds many artifacts.

**Alternatives:**

- A lasting identifier apart from the key, as ReqIF's IDENTIFIER or the MID of StrictDoc: no record of renames, but every artifact would carry a second identifier that authors neither read nor choose, and that an import would have to make up.
- An argument or a macro of `reqman.sty`: LaTeX would read it, but a copy of the package from before it would stop the build.
- A rename inferred from an unchanged text, as Git infers one: no record, but a rename that comes with an alteration would read as a removal and an addition.
- A table of renames in the project file: all renames in one place, but apart from the artifacts they concern, and kept by hand.

**Consequences:** the header of a renamed artifact has one more line, which the predecessor's post-processor does not read: the document shows the artifact under its current identifier alone. The keys that a project has used stay taken.
