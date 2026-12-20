---
version: 3
status: draft
title: Take over a LaTeX specification
relationships:
  refine:
  - HLR-INTEROP.IMPORT-01
  - HLR-INTEROP.VCS-01
coverage:
  verify:
  - TC
---

A project's maintainer takes over with reqman a specification that was written with `reqman.sty`, where it is and as it is.

**Actors:** a maintainer, a human user; an author.

**Preconditions:** the specification builds with the predecessor toolchain, and its tracing report is at hand.

**Main flow:**

1. The maintainer opens the repository that holds the specification. reqman reads its artifact types, its narrative sections, and its artifacts with their identifiers, types, stereotypes, statuses, titles, relationships, obligations and bodies; and the links of its file of external links and of the markers in its source code. It changes no file.
2. reqman reports each construct of a body or a section that its text format cannot express, with the artifact or section, the construct's place and what readers see in its stead. The construct stays where it is.
3. The maintainer requests reqman's checks, and compares them with the predecessor's tracing report: the same unmet obligations, unaccounted artifacts and orphans.
4. reqman also reports the relationships that its default rules do not allow. Where the project means them, the maintainer sets its own rules ([UC-CHECK.RULES-01](CHECK.RULES.md)).
5. An author edits an artifact. In the repository, the maintainer sees that only the lines that state the edit have changed, and that they are laid out like the rest.
6. The project goes on building its document with the predecessor's toolchain.

**Alternative flows:**

- At step 1, a file holds what reqman cannot read, such as an environment that does not end. reqman names the file and the line. Once the maintainer has corrected it in a text editor, reqman displays the specification.
- At step 5, somebody changes the specification in a text editor meanwhile. The client displays what the files then hold, and keeps the author's unsaved edit.

**Outcome:** the project reads, checks and edits its specification with reqman, nothing was lost unknowingly, and it can stop doing so at any time.
