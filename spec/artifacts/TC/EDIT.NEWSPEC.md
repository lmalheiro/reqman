---
version: 4
status: draft
title: Starting a specification
relationships:
  verify:
  - UC-EDIT.NEWSPEC-03
  - FRE-EDIT.NEWOFFER-01
  - FRE-EDIT.NEWFILES-02
  - FRE-EDIT.NEWREPO-01
  - FRE-EDIT.NEWCLASH-01
  - FDS-EDIT.NEWSPEC-04
coverage:
  satisfy:
  - IMP
---

**Method:** automated tests of the editor; client, on Debian 13 and on Windows 11.

**Steps:**

1. Start a specification in an empty directory that lies in no Git repository. Expect in its directory `docs` the main file, named after the directory, a file for each chapter, the two packages, the post-processor and its `latexmkrc`, and the two files of ignored paths; a repository whose one commit holds those files and no other; and the specification open, with the nine types and the sample ([FDS-EDIT.NEWSPEC-04](../FDS/EDIT.NEWSPEC.md), [FRE-EDIT.NEWREPO-01](../FRE/EDIT.NEWREPO.md), [TC-EDIT.SAMPLE-01](EDIT.SAMPLE.md)).
2. Add a high-level requirement at the end of the chapter of high-level requirements, and save it. Expect it in that chapter's file, as a change since the first commit.
3. Build the document with `pdflatex` in the directory `docs`, with nothing of reqman's installation on LaTeX's search path. Expect the PDF, and the requirement among the artifacts that the build lists ([FRE-EDIT.NEWFILES-02](../FRE/EDIT.NEWFILES.md)).
4. Start a specification in a directory of a repository that has a commit. Expect the files written, the repository's commits unchanged, and the specification open for edits.
5. Start one where the file of the chapter of high-level requirements exists already. Expect it refused, naming that file, with no file written and no repository made ([FRE-EDIT.NEWCLASH-01](../FRE/EDIT.NEWCLASH.md)). Do the same in a directory that holds a `.git` which is no repository. Expect it refused, naming that one, which stays as it was ([FDS-EDIT.NEWSPEC-04](../FDS/EDIT.NEWSPEC.md)).
6. Start the desktop client with the path of a directory that holds no specification. Expect the offer to start one there. Accept it, and expect the specification started and open. Start the client again with the path of another such directory, and decline the offer. Expect the welcome page, and nothing written ([FRE-EDIT.NEWOFFER-01](../FRE/EDIT.NEWOFFER.md)).
7. Start the editor's program on a directory that holds no specification. Expect it to end with a message that names its command `new`.
