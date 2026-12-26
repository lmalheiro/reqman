---
version: 4
status: draft
title: Starting a specification
relationships:
  satisfy:
  - ADR-EDIT.NEWSPEC-03
  trace:
  - SDS-INTEROP.LAYOUT-03
  - FDS-ARCH.WINDOW-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

reqman starts a specification in a directory from the template of its release ([ADR-EDIT.NEWSPEC-03](../ADR/EDIT.NEWSPEC.md)).

**Steps:**

1. A client offers to start a specification. The desktop client does so on its welcome page ([FDS-EDIT.WELCOME-01](EDIT.WELCOME.md)) and in the menu of the project ([FDS-EDIT.SWITCH-02](EDIT.SWITCH.md)), where the user then chooses the directory in a dialog of the system. It also asks in a dialog where the directory that the user opens holds no specification ([FDS-ARCH.WINDOW-02](ARCH.WINDOW.md)). The editor's program, given such a directory, ends with a message that names its command `reqman-editor new`, which starts one in a directory and opens it.
2. reqman names the specification after the directory: its name in lower case, with a hyphen for each run of characters other than ASCII letters and digits, and none at either end; or `specification`, where nothing is left. NAME stands for that name below.
3. reqman checks that none of the files to write exists. They are, in the directory `docs`: the main file `NAME.tex`; a file `NAME-PART.tex` for each chapter, whose PART is `intro`, `hlr`, `refinement`, `detailed`, `design`, `built` or `testcases`; `reqman.sty`, `reqman-uml.sty` and `reqman-report.py`, copies of those of the release; `latexmkrc`; `.gitignore`; and `build/.gitignore`. Where the directory lies in no Git repository, reqman also checks that it holds no `.git`: `git init` would take over the settings and the hooks in it, and the commit would start the programs that they name ([REQ-INTEROP.GITREAD-01](../REQ/INTEROP.GITREAD.md)).
4. reqman writes them, and makes the directories that are missing. The main file loads `reqman.sty`, `reqman-uml.sty`, `pgf-umlsd`, `amsmath`, TikZ's shapes for flowcharts, and `lmodern` where the LaTeX distribution holds it. It names `build` as the directory of what a build writes, and takes the directory's name as the document's title. It declares the nine types, and takes in each chapter's file right after the line that opens the chapter. Each chapter's file holds a sentence on what the chapter holds, and its part of the sample ([FDS-EDIT.SAMPLE-01](EDIT.SAMPLE.md)). `latexmkrc` runs the post-processor after each pass of LaTeX. `.gitignore` leaves out what LaTeX and the post-processor write beside the main file, and the document that they make; `build/.gitignore` leaves out all but itself.
5. Where the directory lies in no Git repository, reqman runs `git init` there, adds the files that it wrote, and commits them with the message “Start the specification NAME”. Where Git cannot name the user, the commit names reqman as its author, at an address that reaches nobody.
6. On a system that does not hold LaTeX to the files of a specification, reqman puts this one on the list of those that LaTeX may draw ([FDS-VIEW.CONSENT-01](VIEW.CONSENT.md)).
7. The client opens the specification at its main file.

**Failures:** where a file to write exists, or a `.git` that is no repository, reqman writes nothing, makes no repository, and names what is there; the desktop client then asks for another directory. Where Git fails, the files stay written, and the client shows what Git answered. The specification then opens for reading alone if it lies in no repository ([FDS-ARCH.NOREPO-02](ARCH.NOREPO.md)).

**Invariants:** reqman overwrites no file. It commits only in a repository that it made, and only the files that it wrote. Git runs as reqman's other programs do ([FDS-ARCH.PROGRAMS-02](ARCH.PROGRAMS.md)), and there it heeds the user's settings and hooks, since a new repository has no others.
