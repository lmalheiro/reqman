---
version: 2
status: draft
title: Programs brought by the package
relationships:
  satisfy:
  - HLR-ARCH.STANDALONE-01
  trace:
  - ADR-ARCH.CLIENTS-01
  - ADR-INTEROP.FORMAT-03
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** each version of reqman is one package, which brings every program that reqman runs; and reqman runs each from its own installation before it looks on the system.

- The programs that reqman runs are Git; pdfTeX, with the `kpsewhich` of its library, for the diagrams and for the PDF ([ADR-VIEW.BUILD-01](VIEW.BUILD.md)); Poppler's `pdftocairo`, which makes LaTeX's pages SVG; and Python 3 with Jinja2, and Graphviz's `dot`, with which reqman's copy of the predecessor's post-processor lays out the domain overview ([FDS-VIEW.DOCDOMAIN-01](../FDS/VIEW.DOCDOMAIN.md)), and writes the diagrams, the tables and the report of a PDF.
- LaTeX comes with these packages of TeX Live: the LaTeX base, the recommended and the extra LaTeX packages, the graphics and pictures (PGF, TikZ and the packages built on them, such as `pgf-umlsd`), and the Latin Modern fonts. reqman holds its own copies of `reqman.sty` and `reqman-uml.sty`, in whose place a specification's own copies stand.
- The Debian packages, for Debian and for Ubuntu, name those programs as dependencies, by the names of the packages of the system's archive, which its package manager installs with reqman's ([REQ-ARCH.DEBPKG-01](../REQ/ARCH.DEBPKG.md)).
- The installer for Windows holds the programs itself, under its own directory: a TeX Live tree of the same packages, Poppler, an embeddable Python with Jinja2, Graphviz, and MinGit, the smallest distribution of Git for Windows. Windows 11 has the web view, WebView2.
- reqman looks for each program in its installation's own directories first, then in those that the system's `PATH` lists, and runs it with its installation's directories first on that program's own `PATH` ([FDS-ARCH.PROGRAMS-02](../FDS/ARCH.PROGRAMS.md)).

**Context:** [HLR-ARCH.STANDALONE-01](../HLR/ARCH.STANDALONE.md) asks for a single install, with nothing else to install for the LaTeX of a specification, and takes an edited specification to be in a Git repository. reqman reads the sources without TeX, but LaTeX draws what reqman does not render ([ADR-INTEROP.FORMAT-03](INTEROP.FORMAT.md)) and sets the PDF, and a client counts the changes with Git ([ADR-ARCH.STORAGE-03](ARCH.STORAGE.md)). Debian and Ubuntu package all these programs; Windows has none of them.

**Alternatives:**

- The programs inside the package on every system: the same versions everywhere, but a Debian package of hundreds of megabytes that repeats the archive and misses its security updates, against the custom of the distribution.
- LaTeX packages fetched when a document asks for them, as MiKTeX and Tectonic do: any package of CTAN, but the network at the first drawing, and drawings that depend on a server of others.
- Tectonic, a TeX engine that a Rust program links: one program fewer, but it is XeTeX, which sets fonts otherwise than pdfTeX, with which specifications are built, and it keeps no format of a document's preamble, from which each drawing starts ([FDS-VIEW.PICTURE-03](../FDS/VIEW.PICTURE.md)).
- Git as a library, such as `gix`: no program to bring, but reqman would depend on how much of Git the library covers, where the program is Git itself.
- The domain overview laid out by reqman, in Rust: neither Python nor Graphviz, but a picture that differs from the PDF's, which the predecessor's toolchain lays out with Graphviz.

**Consequences:**

- A LaTeX package outside those of TeX Live above is missing. A specification that uses one holds its files, as this specification holds `reqman.sty` ([REQ-ARCH.NOTHINGELSE-01](../REQ/ARCH.NOTHINGELSE.md)).
- On a system that has none of them, the Debian package installs about 400 megabytes with its dependencies, and the installer for Windows is of the same order.
- reqman's copies of the programs on Windows are updated with reqman's releases, not with the system's.
- A build of reqman from its sources finds the programs on the system, and names those that are missing.
- The checks that need judgement rely on a coding agent that the user installs apart ([HLR-ARCH.STANDALONE-01](../HLR/ARCH.STANDALONE.md)). No package brings one.
