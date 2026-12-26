---
version: 1
status: draft
title: The welcome page
relationships:
  verify:
  - FRE-EDIT.NEWCHOICE-01
  - FDS-EDIT.WELCOME-01
coverage:
  satisfy:
  - IMP
---

**Method:** automated tests of the desktop client; client, on Debian 13 and on Windows 11.

**Setup:** two small specifications, A and B, each in a repository of its own, and a user who has opened none in the client yet. The title of B is `B <i>and</i> "C"`.

**Steps:**

1. Start the desktop client without a path. Expect a window with a page that offers New specification… and Open specification… side by side, with no list below them, and no dialog ([FRE-EDIT.NEWCHOICE-01](../FRE/EDIT.NEWCHOICE.md)).
2. Choose each of the two in turn, and leave its dialog without an answer. Expect the page as it was, each time.
3. Choose Open specification… and A's main file. Expect A in the same window, which takes its title.
4. Choose Close in the menu of the project. Expect the page again, with A below the two choices, under its title and the path of its main file ([FDS-EDIT.WELCOME-01](../FDS/EDIT.WELCOME.md)). Go back in the web view's history, and expect the page to stay. Load the page again, and expect it as it was.
5. Choose New specification… and an empty directory. Expect a specification started there, and displayed in the same window.
6. Open B, move A's directory, and close B. On the page, choose A. Expect a dialog that says why A cannot be opened, and then the page without A.
7. Press Open specification… twice, before its dialog shows, and leave the dialog. Expect no second one.
8. Expect the page to show the title of B as it is written, and nothing in italics. Choose B. Expect B on display.
