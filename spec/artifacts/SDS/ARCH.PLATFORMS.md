---
version: 6
status: draft
title: Builds for each platform
relationships:
  satisfy:
  - REQ-ARCH.OSLIST-01
  - REQ-ARCH.DEBPKG-01
  - REQ-ARCH.BROWSERS-01
  - REQ-ARCH.STABLE-01
  - REQ-ARCH.ONEINSTALL-01
  - ADR-ARCH.INSTALL-01
  trace:
  - SDS-ARCH.CLIENT-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Continuous integration builds each release of reqman into the packages below, from one revision, with the stable compiler that the workspace names ([REQ-ARCH.STABLE-01](../REQ/ARCH.STABLE.md)). Each package of the desktop client installs it in a single step, with the reqman program and the programs that they run ([REQ-ARCH.ONEINSTALL-01](../REQ/ARCH.ONEINSTALL.md), [ADR-ARCH.INSTALL-01](../ADR/ARCH.INSTALL.md)).

**Elements:**

- Debian packages of the desktop client, holding the reqman program beside the shell, for x86-64 and 64-bit ARM processors: one built on Debian 13, for Debian 13 and later releases, and one built on Ubuntu 24.04, for that release and later ones ([REQ-ARCH.OSLIST-01](../REQ/ARCH.OSLIST.md)). Each is built on the oldest release it serves, since a program linked with a newer C library does not run with an older one.
- Each Debian package declares its dependencies by the names of packages of its system's archive: the WebKitGTK web view, GTK and the libraries they need, Git, the TeX Live packages of [ADR-ARCH.INSTALL-01](../ADR/ARCH.INSTALL.md), Poppler's utilities, Python 3 with Jinja2, Graphviz, and the system's utilities that open a file or an address in the application set for it, and nothing else ([REQ-ARCH.DEBPKG-01](../REQ/ARCH.DEBPKG.md)). It recommends `latexmk`, which builds the document of a specification that reqman starts ([FDS-EDIT.SAMPLE-01](../FDS/EDIT.SAMPLE.md)) and which reqman itself never runs. It adds the client to the system's menu of applications, as one that opens LaTeX files.
- An installer for Windows 11 on x86-64, which installs for the user who runs it, without an administrator's rights. It holds, beside reqman's programs, the TeX Live tree, Poppler, Python, Graphviz and MinGit of [ADR-ARCH.INSTALL-01](../ADR/ARCH.INSTALL.md), uses the WebView2 that Windows 11 includes, and adds the client to the Start menu. reqman's programs hold Microsoft's runtime of C and C++ themselves, since Windows 11 does not include it. The installation has a directory of its own, named `reqman`: in one of another name that the user chooses, the installer makes it. An upgrade takes away the programs of others that the earlier version laid out there, all but the TeX Live tree, to which its user may have added packages.
- A disk image of the application for macOS 14 and later on Apple silicon, which holds the same programs as the installer for Windows.
- The web client: the front end's WebAssembly, scripts and styles, which the service serves. When it starts, it checks for WebAssembly and WebGL2, and names what the browser lacks instead of failing without a word ([REQ-ARCH.BROWSERS-01](../REQ/ARCH.BROWSERS.md)).
- The container image and manifests of [SDS-ARCH.DEPLOY-02](ARCH.DEPLOY.md), and the reqman program alone, for workstations and continuous integration, for each system of the desktop client.

**Invariants:** continuous integration installs the Debian 13 package on a fresh Debian 13 system whose only package source is the Debian 13 archive, and starts the client there; and the Ubuntu package likewise on Ubuntu 24.04. It installs and starts the packages for the other systems on those systems, with nothing installed beforehand, and loads the web client in the two latest major releases of Firefox, Chrome, Edge and Safari, as the client tests do ([SDS-TEST.SUITES-02](TEST.SUITES.md)). The build of the installer for Windows, and of the disk image for macOS, lays out no program that it has not checked: each download against a SHA-256 that the build holds, and the TeX Live tree, whose packages change from day to day, against TeX Live's signature, made with the key whose fingerprint the build holds. A check that fails stops the build. On Windows, each program that reqman runs finds every library that it names beside it or among Windows's own.
