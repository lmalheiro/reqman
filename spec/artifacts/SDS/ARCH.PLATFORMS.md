---
version: 3
status: draft
title: Builds for each platform
relationships:
  satisfy:
  - REQ-ARCH.OSLIST-01
  - REQ-ARCH.DEBPKG-01
  - REQ-ARCH.BROWSERS-01
  - REQ-ARCH.STABLE-01
  trace:
  - SDS-ARCH.CLIENT-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

Continuous integration builds each release of reqman into the packages below, from one revision, with the stable compiler that the workspace names ([REQ-ARCH.STABLE-01](../REQ/ARCH.STABLE.md)).

**Elements:**

- Debian packages of the desktop client, holding the reqman program beside the shell, for x86-64 and 64-bit ARM processors: one built on Debian 13, for Debian 13 and later releases, and one built on Ubuntu 24.04, for that release and later ones ([REQ-ARCH.OSLIST-01](../REQ/ARCH.OSLIST.md)). Each is built on the oldest release it serves, since a program linked with a newer C library does not run with an older one.
- The Debian 13 package declares its dependencies by the names of packages of the Debian 13 archive: the WebKitGTK web view, GTK and the libraries they need, the TeX Live and Poppler packages with which reqman publishes and draws ([ADR-VIEW.PUBLISH-02](../ADR/VIEW.PUBLISH.md)), and nothing else ([REQ-ARCH.DEBPKG-01](../REQ/ARCH.DEBPKG.md)).
- The packages for macOS and Windows hold no TeX installation, and the client uses the one that it finds on the machine ([FDS-VIEW.PICTURE-02](../FDS/VIEW.PICTURE.md)).
- A disk image of the application for macOS 14 and later on Apple silicon, and an installer for Windows 11 on x86-64, which uses the WebView2 that Windows 11 includes.
- The web client: the front end's WebAssembly, scripts and styles, which the service serves. When it starts, it checks for WebAssembly and WebGL2, and names what the browser lacks instead of failing without a word ([REQ-ARCH.BROWSERS-01](../REQ/ARCH.BROWSERS.md)).
- The container image and manifests of [SDS-ARCH.DEPLOY-02](ARCH.DEPLOY.md), and the reqman program alone, for workstations and continuous integration, for each system of the desktop client.

**Invariants:** continuous integration installs the Debian 13 package on a fresh Debian 13 system whose only package source is the Debian 13 archive, and starts the client there. It installs and starts the packages for the other systems on those systems, and loads the web client in the two latest major releases of Firefox, Chrome, Edge and Safari, as the client tests do ([SDS-TEST.SUITES-02](TEST.SUITES.md)).
