---
version: 1
status: draft
title: Licences and sources of a release
relationships:
  satisfy:
  - REQ-ARCH.LICENCES-01
  - REQ-ARCH.SOURCES-01
  trace:
  - SDS-ARCH.PLATFORMS-06
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The build of a package collects the licences of all that goes into it, and stops where one is missing ([REQ-ARCH.LICENCES-01](../REQ/ARCH.LICENCES.md)). A release gives the source code that a licence asks for beside the packages, or says in the package where it is ([REQ-ARCH.SOURCES-01](../REQ/ARCH.SOURCES.md)).

**Elements:**

- In every package, reqman's own licence, and a list of the libraries that are compiled into its programs and its page. The build makes the list from the workspace's lock file. It names each library with its version, its licence and the address of its source code, and has the text of the licence as the library itself brings it. The workspace holds the text for each library that brings none. For Rust's standard library, the package holds the texts that the compiler's own distribution has.
- In the installer for Windows, and in the disk image for macOS, an overview of the programs of [ADR-ARCH.INSTALL-01](../ADR/ARCH.INSTALL.md) that it holds. It names each with its version, its licence, the download that it came from and the address of its source code. The texts are in the program's own directory, or, for a program that brings none, beside the overview, with those of the libraries that it loads.
- Of a download that holds more than reqman runs, only the files that the texts name: the program, and what it loads.
- On the page of a release, beside the packages, the source code of the programs under version 2 of the GNU General Public License, which are Git and Poppler. For the other works, the address in the package leads to where their projects publish it.

The licences are in the system's directory of documentation on Debian and Ubuntu, and in one directory of the installation, `licenses`, on Windows.

**Invariants:** the build lays out no program whose download the overview does not name, so that a new version of a program brings its licences up to date with it. It checks the source code that it gives as it checks the programs ([SDS-ARCH.PLATFORMS-06](ARCH.PLATFORMS.md)).
