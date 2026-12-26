---
version: 1
status: draft
title: Licences and sources of a release
relationships:
  verify:
  - REQ-ARCH.LICENCES-01
  - REQ-ARCH.SOURCES-01
  - SDS-ARCH.LICENCES-01
coverage:
  satisfy:
  - IMP
---

**Method:** scripted steps that continuous integration runs on each release; inspection of the release's page, for the last step.

**Steps:**

1. Build each package, and look into it. Expect reqman's licence there, and a text for every library that the lock file names for the programs of that system and for the page ([REQ-ARCH.LICENCES-01](../REQ/ARCH.LICENCES.md)).
2. Take the text away that the workspace holds for a library that brings none, and build the list again. Expect the build stopped, with a message that names the library ([SDS-ARCH.LICENCES-01](../SDS/ARCH.LICENCES.md)).
3. Install the package for Windows. Expect the overview, each licence at the place that the overview gives for it, and each file of Poppler and of Graphviz named with its licence ([SDS-ARCH.LICENCES-01](../SDS/ARCH.LICENCES.md)).
4. Give the build of the installer another address for one of its programs. Expect it stopped before any download, naming the text that does not name that address ([SDS-ARCH.LICENCES-01](../SDS/ARCH.LICENCES.md)).
5. Open the page of the release. Expect the source code of Git and of Poppler beside the packages, of the versions that the installer holds. Follow each address of the overview. Expect the source code of its program there ([REQ-ARCH.SOURCES-01](../REQ/ARCH.SOURCES.md)).
