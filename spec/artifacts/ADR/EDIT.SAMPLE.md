---
version: 1
status: draft
title: Sample of a small notes program
relationships:
  satisfy:
  - FRE-EDIT.SAMPLETYPES-01
  - FRE-EDIT.SAMPLEDRAW-01
  - FRE-EDIT.SAMPLEMODEL-01
  - FRE-EDIT.SAMPLECLEAN-01
  trace:
  - ADR-EDIT.NEWSPEC-02
coverage:
  satisfy:
  - FDS
---

**Decision:** the template of a new specification ([ADR-EDIT.NEWSPEC-02](EDIT.NEWSPEC.md)) holds the specification of a small program that keeps notes, in one domain, `NOTES`.

- One artifact of each type that the template declares but the implementation, each in the chapter of its level: a high-level requirement, a use case that refines it, a base and a functional requirement that derive from it, a decision that satisfies them, a structural and a functional design that satisfy the decision, and a test case that verifies them. Each declares the obligations of its type ([FRE-EDIT.SAMPLETYPES-01](../FRE/EDIT.SAMPLETYPES.md)).
- The structural design holds a class diagram, and the functional design a sequence diagram with an asynchronous call. The chapter of high-level requirements holds the diagram of the domain, and that of the high-level refinement the local diagram of the high-level requirement. A seventh chapter, As Built, describes the program in a package diagram and a class diagram ([FRE-EDIT.SAMPLEDRAW-01](../FRE/EDIT.SAMPLEDRAW.md)).
- The introduction holds The Refinement Model and Conventions, as this specification's own introduction does ([FRE-EDIT.SAMPLEMODEL-01](../FRE/EDIT.SAMPLEMODEL.md)).
- The sample holds no code. Conventions shows a marker as it is written in code, and says that the obligations that markers meet stay open until the code is written.
- The template carries a copy of the post-processor, and a `latexmkrc` that runs it, so that a build with `latexmk` draws the diagram of the domain and the local diagram too.
- The template's sources are files of their own in reqman's repository, under `docs/template`, which reqman's own checks of its code do not read. The program takes them in when it is built. A test starts a specification, checks it, and finds no breach ([FRE-EDIT.SAMPLECLEAN-01](../FRE/EDIT.SAMPLECLEAN.md)).

**Context:** [HLR-EDIT.SAMPLE-01](../HLR/EDIT.SAMPLE.md). A new specification declares the nine types of this one ([ADR-EDIT.NEWSPEC-02](EDIT.NEWSPEC.md)). Its author may know neither reqman nor its LaTeX.

**Alternatives:**

- This specification as the sample: real, but long, and about reqman rather than about a program that a reader grasps at once.
- A sample in a specification apart, which the help opens: nothing to delete, but a new specification would start empty, against [HLR-EDIT.SAMPLE-01](../HLR/EDIT.SAMPLE.md).
- A file of code beside the documents, with a marker: the implementation shown too, but a file written among the project's own code.
- No post-processor, as before: a build with LaTeX alone, but a PDF without the diagram of the domain and the local diagram that the sample is there to show.

**Consequences:** the author deletes the sample artifact by artifact, from the test case up, since reqman deletes an artifact only where nothing refers to it. The check of a new specification reports the obligations to code as unmet. A build with `latexmk` runs the copy of the post-processor, which takes Python with Jinja2, and Graphviz; the packages of reqman bring them, and a build with `pdflatex` alone leaves out what the post-processor makes. The copies stay those of the release that wrote them.
