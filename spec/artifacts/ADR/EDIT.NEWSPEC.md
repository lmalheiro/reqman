---
version: 3
status: draft
title: New specifications from a template
relationships:
  satisfy:
  - FRE-EDIT.NEWOFFER-01
  - FRE-EDIT.NEWFILES-02
  - FRE-EDIT.NEWREPO-01
  - FRE-EDIT.NEWCLASH-01
  trace:
  - ADR-INTEROP.FORMAT-03
  - ADR-ARCH.INSTALL-02
coverage:
  satisfy:
  - FDS
---

**Decision:** reqman starts a specification from a template that each of its releases holds, as [SDS-INTEROP.LAYOUT-03](../SDS/INTEROP.LAYOUT.md) foresees for a new project.

- The clients offer it where a user opens a directory that holds no specification ([FRE-EDIT.NEWOFFER-01](../FRE/EDIT.NEWOFFER.md)). The desktop client offers it in a dialog, and also where it has none to display, beside opening one ([ADR-EDIT.WELCOME-01](EDIT.WELCOME.md)). The editor's program offers it in the message that it ends with, which names its command `new`.
- The files go into a directory `docs` in the chosen one, which leaves the rest to the project's code. The main file takes the chosen directory's name, in lower case, with a hyphen for each run of other characters than letters and digits. Its title is that name as it is.
- The main file declares the nine types of this specification, in the order of its refinement, and a chapter for each of its levels, each in a file of its own: an introduction, the high-level requirements, the high-level refinement, the detailed refinement, the designs, the program as built and the test cases. Each holds its part of the sample ([ADR-EDIT.SAMPLE-01](EDIT.SAMPLE.md)).
- Copies of `reqman.sty`, `reqman-uml.sty` and the post-processor stand beside the main file, with a `latexmkrc` that runs the post-processor. What a build writes goes to a directory `build`, which the repository keeps, empty ([FRE-EDIT.NEWFILES-02](../FRE/EDIT.NEWFILES.md)).
- Where the directory lies in no repository, reqman makes one there, and commits the files that it wrote, in the name that Git knows for the user, or else in its own ([FRE-EDIT.NEWREPO-01](../FRE/EDIT.NEWREPO.md)). In a repository that exists already, it commits nothing.
- Where a file to write exists, reqman writes none ([FRE-EDIT.NEWCLASH-01](../FRE/EDIT.NEWCLASH.md)).

**Context:** [HLR-EDIT.NEWSPEC-02](../HLR/EDIT.NEWSPEC.md). The LaTeX sources are the master ([ADR-INTEROP.FORMAT-03](INTEROP.FORMAT.md)), and editing takes a Git repository for granted ([REQ-ARCH.GITREPO-01](../REQ/ARCH.GITREPO.md)). The stakeholder's specifications keep their main file in a directory `docs`, with a file per chapter.

**Alternatives:**

- A main file that declares no type: nothing chosen for the user, but the editor offers no type until the user has written the declarations by hand.
- The types and the chapters chosen in a dialog: what each project wants from the start, but questions before the first artifact, on a model that the user does not know yet. A template of the project's own can come later.
- The packages found in reqman's installation rather than copied: one copy to keep up to date, but a build without reqman would stop at the first package.
- The files in the chosen directory itself: one directory less, but the chapters would mingle with the project's code and other files.
- No repository: nothing done that the user did not ask for, but the specification would open for reading alone until the user runs `git init` ([FDS-ARCH.NOREPO-02](../FDS/ARCH.NOREPO.md)).
- A commit in a repository that exists already: the files recorded at once, but on whichever branch the user is working, under the hooks and rules of the user's own repository.

**Consequences:** a new specification starts with the refinement model of this one, which its author changes in the main file as any other text. Its copies of the packages stay those of the release that wrote them, until the author replaces them. Where Git knows nobody, the first commit is in reqman's name. A build with `latexmk` runs the copy of the post-processor ([ADR-EDIT.SAMPLE-01](EDIT.SAMPLE.md)). One with `pdflatex` alone leaves out the tracing report and the diagrams that the post-processor makes, which the editor shows all the same.
