---
version: 1
status: draft
title: Programs from the installation
relationships:
  verify:
  - FDS-ARCH.PROGRAMS-01
coverage:
  satisfy:
  - IMP
---

**Method:** automated tests of reqman's crates.

**Steps:**

1. Lay out an installation with a program in one of its directories, and a program of the same name in another directory of the `PATH`. Expect the installation's program found ([FDS-ARCH.PROGRAMS-01](../FDS/ARCH.PROGRAMS.md)).
2. Leave the installation out. Expect the program on the `PATH` found, and a name that neither holds reported as missing.
3. Start a program found so. Expect the installation's directories first on its `PATH`.
4. On a machine with LaTeX, draw a diagram of a specification that holds no `reqman.sty`. Expect it drawn with reqman's copy; and, with a `reqman.sty` of the specification's own, drawn with that one.
