---
version: 3
status: draft
title: Start a specification
relationships:
  refine:
  - HLR-EDIT.NEWSPEC-02
coverage:
  verify:
  - TC
---

A developer starts a specification in an empty directory, and writes its first artifact.

**Actor:** a developer, a human user.

**Preconditions:** reqman is installed on the developer's machine ([UC-ARCH.SETUP-02](ARCH.SETUP.md)). The directory is empty, and lies in no Git repository.

**Main flow:**

1. The developer starts reqman's desktop client from the system's menu of applications. reqman offers the choice between starting a specification and opening one.
2. The developer chooses to start one, and then the empty directory.
3. reqman writes there the files of a specification named after the directory, which declares its types of artifact and holds a sample of each ([UC-EDIT.SAMPLE-01](EDIT.SAMPLE.md)). It makes the directory a Git repository whose first commit holds those files, and opens the specification in a window of its own.
4. The developer adds a high-level requirement at the end of the chapter of high-level requirements, beside the sample's, and saves it. The chapter's file holds it, and reqman marks it as a change since the first commit.

**Alternative flows:**

- At step 1, the developer starts reqman with the path of the directory, from a terminal. reqman finds no specification there, and offers to start one. The flow goes on at step 3.
- At step 2, the developer is asked for the directory, and names none. reqman offers the choice of step 1 again.
- At step 2, the directory lies in a Git repository, such as that of the project's code. reqman writes the files and makes no commit: the developer commits them with their other work.
- At step 3, a file that reqman would write exists already. reqman writes nothing, names the file, and asks for another directory.
- After step 4, the developer builds the document with a LaTeX distribution installed apart from reqman. LaTeX builds it with the files that reqman wrote, and the PDF holds the requirement after the sample's.

**Outcome:** the developer has a specification of their own in a repository, and neither copied nor wrote its frame by hand.
