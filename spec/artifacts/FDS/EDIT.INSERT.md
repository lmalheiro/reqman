---
version: 1
status: draft
title: Inserting a diagram
relationships:
  satisfy:
  - ADR-EDIT.INSERT-01
  trace:
  - FDS-EDIT.PREVIEW-01
  - FDS-VIEW.DOCDOMAIN-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The text editor of a body inserts the LaTeX of a diagram at the cursor ([ADR-EDIT.INSERT-01](../ADR/EDIT.INSERT.md)).

**Steps:**

1. The bar of the text editor holds a menu of diagrams with five entries: local diagram, diagram of the domain, class diagram, package diagram and sequence diagram. Each has a key, which the text editor takes while it has the focus: Alt Shift with L, D, C, P or S. The list of keys names them.
2. The page holds the five texts. Below, ID stands for the artifact being edited, which `\ reqid` names in its own body whatever its version, DOMAIN for its domain, and LABEL for its type and SUBID in lower case, with a hyphen for each dot.

   - The local diagram: `\ localreqdiagram*{LABEL-around}{ID}{The artifacts around ID}`. The label names files of the build, so it holds no colon, which Windows refuses in a file's name.
   - The diagram of the domain: `\ reqdomaindiagram{DOMAIN}{The artifacts of DOMAIN}`.
   - The class diagram: a picture of two classes, each with a public field, a private field and an operation; one holds the other, with their multiplicities, and uses it.
   - The package diagram: a picture of two packages, one of which uses the other.
   - The sequence diagram: an actor and two objects; a call with its answer, a call of an object to itself, and an asynchronous message.

   In a passage of a section, ID is the identifier of the section's first artifact. Where the section holds none, the first two entries are disabled. So is the first for a new artifact, until it is saved.
3. An entry inserts its text as one transaction of the text editor, so that one undo takes it out: on lines of its own, indented as the line of the cursor. It then selects the first name to change.
4. The index names the packages that the main file loads. Where that file does not load the package that a text takes, the entry is disabled, and names the package.
5. The editor draws `\ localreqdiagram`, starred or not, as it draws `\ reqdomaindiagram`: the copy of the post-processor lays out its parts from what the session holds ([FDS-VIEW.DOCDOMAIN-01](VIEW.DOCDOMAIN.md)), and the drawing's prologue sets `\ reqmanfloatsfalse`. Where the specification holds the package of an earlier release, which puts a local diagram in a figure all the same, the prologue defines the macro that does so anew. The text of an artifact shows the diagram too, where the import into Markdown leaves it out.

**Invariants:** an insertion changes the draft alone. A test draws each of the five texts with the packages of the template, where LaTeX is installed.
