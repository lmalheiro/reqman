---
version: 1
status: draft
title: Specification in version control
coverage:
  refine:
  - UC-INTEROP.REPO-01: Show a developer reading and changing a specification's text files in the repository beside the code, and reviewing the change in a pull request.
  deriveReqt:
  - FRE-INTEROP.STABLE-01: "Settle what writing a change does to the files: every artifact that the change does not alter keeps its lines, in place."
  - FRE-INTEROP.EDITABLE-01: Keep the files readable and editable in a text editor, so that developers and agents can change the specification outside reqman (HLR-INTEROP.EXTERNAL-01).
  - FRE-EDIT.INPLACE-01: "Settle what writing an edit does to the artifact that it alters: only the passages that state what the edit changes are rewritten, and comments and layout stay."
  - FRE-EDIT.ADDITIONS-01: "Settle how what an edit adds is laid out: as the specification lays out the rest, since each project has its own way of writing."
  - FRE-INTEROP.NOTICED-01: "Settle what a client does when the files that it displays change outside reqman: it displays what they then hold."
  satisfy:
  - ADR-INTEROP.FORMAT-02: Choose the text format of a specification in a repository. Candidates include the reqman.sty LaTeX format, Markdown with structured front matter, and a purpose-built language; the requirements-as-code appendix surveys the formats in use.
  - ADR-ARCH.STORAGE-03: "Decide how reqman reads and writes a specification in its repository while the repository holds the only copy, including what is not text of the specification: suspect marks, conflicts, reviews, findings, threads and provenance."
---

reqman shall keep a project's specification in a version-control repository, as text files in which a change to one artifact alters only the lines that hold that artifact.

*Rationale:* the governed system's code lives in a repository. A specification kept beside it is reviewed in the same pull requests, tagged with the same releases, and read by coding agents with the tools they already use. In the bootstrap release the repository holds the only copy of a specification; from a later release the service holds one too ([HLR-INTEROP.SYNC-01](INTEROP.SYNC.md)).
