---
version: 2
status: draft
title: reqman alone on a bare machine
relationships:
  verify:
  - UC-ARCH.SETUP-02
  - REQ-ARCH.ONEINSTALL-01
  - REQ-ARCH.NOTHINGELSE-01
  - REQ-ARCH.OWNWINDOW-01
  - REQ-ARCH.GITREPO-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, on fresh systems of Debian 13, Ubuntu 24.04 and Windows 11, each with nothing installed beyond the operating system, and with a copy of a clone of this specification's repository.

**Steps:**

1. Install reqman's package for the system in one step: with the system's package manager, from the system's archive alone, on Debian and Ubuntu; with its installer, as a user who is no administrator, on Windows. Expect it installed, with no other installation asked for ([REQ-ARCH.ONEINSTALL-01](../REQ/ARCH.ONEINSTALL.md)).
2. Start reqman from the system's menu, and choose the main file of the clone. Expect the specification in a window of reqman's own, and no web browser started ([REQ-ARCH.OWNWINDOW-01](../REQ/ARCH.OWNWINDOW.md)).
3. Open the domain overview, an artifact with a sequence diagram, and a figure of a domain. Expect each drawn ([REQ-ARCH.NOTHINGELSE-01](../REQ/ARCH.NOTHINGELSE.md)); on Windows, once the user has agreed to it ([REQ-VIEW.CONSENT-01](../REQ/VIEW.CONSENT.md)).
4. Carry out the main flow of [UC-ARCH.SETUP-02](../UC/ARCH.SETUP.md). Expect its outcome.
5. Copy the specification's directory out of the repository, and open the copy. Expect it displayed, no edit offered, and a notice that edits need a Git repository ([REQ-ARCH.GITREPO-01](../REQ/ARCH.GITREPO.md)).
