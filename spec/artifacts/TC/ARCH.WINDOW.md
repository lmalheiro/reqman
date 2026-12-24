---
version: 1
status: draft
title: The desktop client's window
relationships:
  verify:
  - FDS-ARCH.WINDOW-01
  - REQ-ARCH.OWNWINDOW-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, on Debian 13 and on Windows 11.

**Steps:**

1. Start the desktop client without a path. Expect a dialog that asks for a main file. Choose one. Expect a window named after the specification, which displays it ([FDS-ARCH.WINDOW-01](../FDS/ARCH.WINDOW.md)).
2. List the programs that run. Expect no web browser among them, and the page served on the loopback interface alone ([REQ-ARCH.OWNWINDOW-01](../REQ/ARCH.OWNWINDOW.md)).
3. Request the page's data from that port without the key. Expect it refused.
4. Leave an edit unsaved, close the window, and start the client again on the same specification. Expect the edit offered back.
5. Follow a link to a web page in an artifact's text. Expect it in the system's web browser, and the window unchanged.
6. Download the PDF. Expect it in the directory of downloads, and open in the system's viewer.
7. Close the window. Expect the client ended, and nothing answering on the port.
8. Start the client with a LaTeX file that is no specification. Expect a dialog that says why.
9. Start the client without a path, and choose no main file. Expect it to offer to start a specification. Decline, and expect the client ended.
