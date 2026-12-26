---
version: 4
status: draft
title: Packages for each platform
relationships:
  verify:
  - REQ-ARCH.DEBPKG-01
  - REQ-ARCH.OSLIST-01
  - REQ-ARCH.BROWSERS-01
  - SDS-ARCH.PLATFORMS-06
coverage:
  satisfy:
  - IMP
---

**Method:** scripted steps that continuous integration runs on each release; client.

**Steps:**

1. Build every package of the release. Expect all of them built from one revision, with the stable compiler that the workspace names ([SDS-ARCH.PLATFORMS-06](../SDS/ARCH.PLATFORMS.md)).
2. Install the Debian 13 package on a fresh Debian 13 system whose only package source is the Debian 13 archive. Expect it installed, the client started and a document published there in PDF; and its dependencies to name packages of that archive alone ([REQ-ARCH.DEBPKG-01](../REQ/ARCH.DEBPKG.md), [SDS-ARCH.PLATFORMS-06](../SDS/ARCH.PLATFORMS.md)).
3. Install and start the client on each system of [REQ-ARCH.OSLIST-01](../REQ/ARCH.OSLIST.md), on each processor named. Expect the client tests passed on each ([REQ-ARCH.OSLIST-01](../REQ/ARCH.OSLIST.md)).
4. Load the web client in the two latest major releases of Firefox, Chrome, Edge and Safari. Expect the client tests passed in each ([REQ-ARCH.BROWSERS-01](../REQ/ARCH.BROWSERS.md)).
5. Load it in a browser with WebGL2 turned off. Expect it to name what the browser lacks ([SDS-ARCH.PLATFORMS-06](../SDS/ARCH.PLATFORMS.md)).
6. Build the installer for Windows with one of its SHA-256 digests altered, and again with another fingerprint for TeX Live's key. Expect each build stopped at that check, naming the download that failed it ([SDS-ARCH.PLATFORMS-06](../SDS/ARCH.PLATFORMS.md)).
7. Install the installer for Windows over an earlier version that laid out a library which it does not carry, and to whose TeX Live tree the user has added a package. Expect the library gone, and the package kept. Tell another installation to go into a directory that holds a folder `python` of the user's. Expect it in a directory `reqman` there, and the user's folder as it was, also once reqman is uninstalled ([SDS-ARCH.PLATFORMS-06](../SDS/ARCH.PLATFORMS.md)).
