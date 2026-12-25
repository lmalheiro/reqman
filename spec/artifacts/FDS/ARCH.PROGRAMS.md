---
version: 2
status: draft
title: Programs from reqman's installation
relationships:
  satisfy:
  - ADR-ARCH.INSTALL-01
  - REQ-ARCH.NOTHINGELSE-01
  trace:
  - FDS-VIEW.PICTURE-03
  - FDS-VIEW.DOCDOMAIN-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Each time that reqman runs another program, it finds it, and starts it, so that its own installation's copy comes first ([ADR-ARCH.INSTALL-01](../ADR/ARCH.INSTALL.md)).

**Steps:**

1. Take the directories of programs of reqman's installation, which lie beside reqman's executable: under its directory on Windows, `tex/bin/windows`, `poppler/bin`, `python`, `graphviz/bin` and `git/cmd`; on Linux, the same under `lib/reqman` beside the directory of the executable. Those that exist are the installation's. A Debian package has none, since the system's archive brings its programs.
2. Look for the program in those directories first, then in those that the `PATH` of reqman's environment lists by an absolute path: by its name, and on Windows by its name with `.exe`. Python is `python` there, rather than `python3`.
3. Start it with the installation's directories before the others on its own `PATH`, and without those given relative to the working directory, so that what it starts in turn comes from the same installation: `dot` for Python, and the helpers of TeX's library for `pdflatex`. On Windows, start it without a window. The desktop client has no console that the program could share, and the system would open one for it, in a window over the client's.
4. For LaTeX, follow the specification's own directories with one that holds the copies of `reqman.sty` and `reqman-uml.sty` that reqman was built with. A specification that holds none of them still has them, and one that holds its own has those.

**Failures:** where neither the installation nor the system holds a program, as with a build of reqman's sources on a machine without it, reqman names the program and what needs it. Everything that needs no such program works.

**Invariants:** reqman starts no program that a specification's repository holds. The macros of a specification run inside LaTeX alone, in its sandbox ([REQ-INTEROP.SANDBOX-01](../REQ/INTEROP.SANDBOX.md)).
