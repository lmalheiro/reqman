---
version: 2
status: draft
title: The desktop client's window
relationships:
  verify:
  - FDS-ARCH.WINDOW-02
  - REQ-ARCH.OWNWINDOW-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, on Debian 13 and on Windows 11.

**Steps:**

1. Start the desktop client without a path. Expect a window with the welcome page ([FDS-EDIT.WELCOME-01](../FDS/EDIT.WELCOME.md)). Choose to open a specification, and its main file. Expect the window named after the specification, which it displays ([FDS-ARCH.WINDOW-02](../FDS/ARCH.WINDOW.md)). Start the client with the path of that main file. Expect the same, without the welcome page.
2. List the programs that run. Expect no web browser among them, and the page served on the loopback interface alone ([REQ-ARCH.OWNWINDOW-01](../REQ/ARCH.OWNWINDOW.md)).
3. Request the page's data from that port without the key. Expect it refused.
4. Leave an edit unsaved, close the window, and start the client again on the same specification. Expect the edit offered back.
5. Follow a link to a web page in an artifact's text. Expect it in the system's web browser, and the window unchanged.
6. Download the PDF. Expect it in the directory of downloads, and open in the system's viewer.
7. Close the window. Expect the client ended, and nothing answering on the port.
8. Start the client with a LaTeX file that is no specification. Expect a dialog that says why, and then the welcome page.
9. Close the window while it shows the welcome page. Expect the client ended.
