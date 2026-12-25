---
version: 1
status: draft
title: The desktop client's window
relationships:
  satisfy:
  - ADR-ARCH.CLIENTS-01
  - REQ-ARCH.OWNWINDOW-01
  trace:
  - SDS-ARCH.CLIENT-01
  - FDS-TENANT.ENTRY-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The desktop client opens a specification in a window of its own, whose web view shows the editor's page ([ADR-ARCH.CLIENTS-01](../ADR/ARCH.CLIENTS.md)).

**Steps:**

1. The user starts the desktop client from the system's menu of applications, from a LaTeX file in the system's file manager, or from a terminal with the path of a specification.
2. Without a path, a dialog of the system asks for the specification's main file. Where the user chooses none, the client offers to start a specification, in a directory that the user then chooses, and ends if the user declines. Where the path names a directory that holds no specification, the client offers to start one there ([FDS-EDIT.NEWSPEC-02](EDIT.NEWSPEC.md)).
3. The client opens the specification, and serves the editor's page for it from its own process, as the editor does on a workstation ([FDS-TENANT.ENTRY-02](TENANT.ENTRY.md)): on the loopback interface, with a key drawn at random. The port follows from the main file's path, so that the page's origin, and with it what the page keeps of unsaved edits and pins ([ADR-EDIT.KEEP-01](../ADR/EDIT.KEEP.md)), stays the same from one start to the next. Where that port is taken, the system assigns one.
4. The client opens a window named after the specification, whose web view, WebKitGTK on Linux and WebView2 on Windows, loads the page with the key. The web view keeps its data in reqman's own directory of the user's data.
5. A link to anything but the page opens in the system's application for it, such as its web browser. The window stays as it was.
6. A file that the page saves, such as the PDF, goes to the user's directory of downloads, and opens in the system's application for it.
7. From the menu of the project, the user turns the window to another specification, or closes the one on display and chooses the next as in step 2 ([FDS-EDIT.SWITCH-01](EDIT.SWITCH.md)).
8. Closing the window stops serving the page, and ends the client.

**Failures:** where the specification cannot be opened or started, a dialog says why, and the client asks for another, as in step 2. Where the system lacks the web view, the client names it before it ends.

**Invariants:** the page is served on the loopback interface alone, and only with the key. No web browser runs for it ([REQ-ARCH.OWNWINDOW-01](../REQ/ARCH.OWNWINDOW.md)).
