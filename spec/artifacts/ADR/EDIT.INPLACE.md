---
version: 1
status: draft
title: Sources rewritten in place
relationships:
  satisfy:
  - FRE-EDIT.INPLACE-01
  - FRE-EDIT.ADDITIONS-01
  - FRE-EDIT.BROKEN-01
  - FRE-INTEROP.STABLE-01
  trace:
  - ADR-INTEROP.FORMAT-03
  - ADR-EDIT.EDITOR-02
coverage:
  satisfy:
  - FDS
---

**Decision:** the LaTeX sources of a specification are its only master. reqman writes an edit by rewriting them in place: it finds the passages that state what the edit changes, and replaces those alone.

- When it reads the sources, reqman notes where each part of an artifact stands in its file: each argument of its environment, its body, and the statement of each relationship and obligation. An edit replaces the parts that it changes. The rest keeps its bytes, comments and line breaks included ([FRE-EDIT.INPLACE-01](../FRE/EDIT.INPLACE.md)).
- What an edit adds is laid out as most artifacts of the specification are ([FRE-EDIT.ADDITIONS-01](../FRE/EDIT.ADDITIONS.md)).
- reqman applies an edit to the text in memory, and reads and checks the result as it does the files. It writes the files only if the edit brings in nothing that breaks the document ([FRE-EDIT.BROKEN-01](../FRE/EDIT.BROKEN.md)).

**Context:** a specification is written in LaTeX ([ADR-INTEROP.FORMAT-03](INTEROP.FORMAT.md)), by hand in a text editor as well as in reqman's forms ([HLR-INTEROP.EXTERNAL-01](../HLR/INTEROP.EXTERNAL.md)). Its files hold what the model of a specification does not: comments, line breaks, the order of statements, and constructs that reqman does not know. Reviewers read the differences between their versions.

**Alternatives:**

- Each edited artifact written again from the model: one style everywhere, and less to program, but the first edit of an artifact would drop its comments and alter each of its lines.
- A syntax tree of the whole document that keeps every character: as exact, but how LaTeX reads a file depends on the macros that the file defines, so no grammar covers it, while an edit concerns only a few macros of the package.
- Another master, such as Markdown or a database, from which reqman writes the LaTeX: one form to edit, but whatever is written by hand in the LaTeX would be lost at the next writing.

**Consequences:** an edit made in a form reads, in a pull request, as one made by hand. reqman can edit a specification whoever laid it out. The search for the passages must hold for every way of writing the package's macros, so it is tested on whole specifications, which an edit that changes nothing must leave byte for byte as they are. Writing an edit takes the whole text of the files that it touches, so a client sends the service what the edit states, and the service writes the files.
