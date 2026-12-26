---
version: 1
status: draft
title: Writing the sample
relationships:
  satisfy:
  - ADR-EDIT.SAMPLE-01
  trace:
  - FDS-EDIT.NEWSPEC-03
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman writes the sample of a new specification from the template of its release ([ADR-EDIT.SAMPLE-01](../ADR/EDIT.SAMPLE.md)).

**Steps:**

1. The template lies in reqman's repository, under `docs/template`: the main file, a file for each of the seven chapters, and `latexmkrc`. The editor's program takes them in when it is built, with `reqman.sty`, `reqman-uml.sty` and `reqman-report.py` from `docs/tools`. In the names and the texts of the files, `NAME` stands for the name that [FDS-EDIT.NEWSPEC-03](EDIT.NEWSPEC.md), step 2, gives the specification, and `TITLE` for its title. reqman writes both in their places.
2. The introduction holds The Refinement Model: the nine types, each with what it stands for, the table of their stereotypes, and a table of the kinds of relationship with the roles that each joins. It holds Conventions: the patterns of EARS, each with an example about the program of the sample; the form of an identifier, and when its version goes up; and a marker in a listing, as code writes it.
3. The sample's artifacts are in the domain `NOTES`:

   - `HLR-NOTES.KEEP-01`: notes kept from one session to the next;
   - `UC-NOTES.WRITE-01`, which refines it: a writer writes a note, and finds it again;
   - `REQ-NOTES.SIZE-01` and `FRE-NOTES.SAVE-01`, which derive from it: the size of a note, and a note saved when its writer asks;
   - `ADR-NOTES.STORE-01`, notes kept in files of text, which satisfies the two;
   - `SDS-NOTES.MODEL-01`, with a class diagram of a notebook and its notes, and `FDS-NOTES.SAVE-01`, with a sequence diagram of a writer, the editor and the store, in which the store writes asynchronously; both satisfy the decision;
   - `TC-NOTES.SAVE-01`, which verifies the use case, the two requirements and the two designs.

   Each but the last declares the obligations of its type, as The Refinement Model says. A test case ends the refinement, and declares none.
4. The chapter of high-level requirements holds the diagram of the domain `NOTES`, and the high-level refinement the local diagram of `HLR-NOTES.KEEP-01`. As Built holds a package diagram and a class diagram of the program.
5. `latexmkrc` has `latexmk` run the post-processor beside the main file after each pass of LaTeX, on what that pass wrote in `build`, until nothing changes any more. It is written in Perl alone, which `latexmk` runs on Linux and on Windows alike.

**Failures:** where Python, Jinja2 or Graphviz is missing, a build with `latexmk` goes on without the diagrams that the post-processor lays out, and its log says why.

**Invariants:** the template names no artifact of this specification. A test of the program starts a specification, imports it, checks it with the core library, and finds no breach; and, where LaTeX is installed, builds it with `latexmk` without an error.
