---
version: 1
status: draft
title: Switching specifications
relationships:
  verify:
  - UC-EDIT.SWITCH-01
  - FRE-EDIT.SWITCHIN-01
  - FRE-EDIT.SWITCHLAST-01
  - FRE-EDIT.SWITCHGONE-01
  - FRE-EDIT.SWITCHCLOSE-01
  - FDS-EDIT.SWITCH-01
coverage:
  satisfy:
  - IMP
---

**Method:** automated tests of the desktop client, of the editor and of the page; client, on Debian 13 and on Windows 11.

**Setup:** three small specifications, A, B and C, each in a repository of its own.

**Steps:**

1. Open A, B and C in turn in the desktop client. Expect in the menu of the project, with C on display, B and then A, each under its title and the path of its main file ([FRE-EDIT.SWITCHLAST-01](../FRE/EDIT.SWITCHLAST.md)).
2. Open twelve specifications in turn. Expect the last ten on the list kept, the latest first, each once ([FDS-EDIT.SWITCH-01](../FDS/EDIT.SWITCH.md)).
3. With an unsaved edit in C, choose A in the menu. Expect A in the same window, which takes its title, and no question asked. Choose C. Expect the edit as it was left ([FRE-EDIT.SWITCHIN-01](../FRE/EDIT.SWITCHIN.md)).
4. Move B's directory, and choose B in the menu. Expect a dialog that says why B cannot be opened, A still on display, and B no longer on the list ([FRE-EDIT.SWITCHGONE-01](../FRE/EDIT.SWITCHGONE.md)).
5. Choose Open specification… and B's main file in its new place; then New specification… and an empty directory. Expect each displayed in the window in turn ([FRE-EDIT.SWITCHIN-01](../FRE/EDIT.SWITCHIN.md)).
6. Choose Close. Expect the dialog of the client's start. Choose A. Expect A on display. Choose Close again, and then neither a main file nor a new specification. Expect the client ended ([FRE-EDIT.SWITCHCLOSE-01](../FRE/EDIT.SWITCHCLOSE.md)).
7. Open A's page in a web browser, and as a user signed in to a shared editor. Expect the menu to offer the PDF alone, and the index to hold no list. Post a choice to the client from an address other than its page's. Expect it ignored ([FDS-EDIT.SWITCH-01](../FDS/EDIT.SWITCH.md)).
