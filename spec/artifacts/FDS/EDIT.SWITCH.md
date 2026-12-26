---
version: 2
status: draft
title: Switching specifications
relationships:
  satisfy:
  - ADR-EDIT.SWITCH-02
  trace:
  - FDS-ARCH.WINDOW-02
  - FDS-EDIT.NEWSPEC-04
  - FDS-EDIT.WELCOME-01
  - FDS-EDIT.KEEP-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The desktop client turns its window to another specification when its page asks ([ADR-EDIT.SWITCH-02](../ADR/EDIT.SWITCH.md)).

**Steps:**

1. Serving a specification, the client puts it first on the list of those opened lately, which it keeps in `reqman/recent.json` in the user's directory of local data: ten at most, each once, by the path of its main file and its title. It gives the page, with the index, the others on the list. The service gives them to the machine's own user alone: neither a web browser nor anybody signed in to a shared editor receives them.
2. The menu of the project, first in the bar at the top, offers: New specification…, Open specification…, the specifications opened lately, under their title and the path of their main file, Close, the PDF ([FDS-VIEW.DOWNLOAD-03](VIEW.DOWNLOAD.md)), its build ([FDS-VIEW.BUILD-01](VIEW.BUILD.md)), and the skills for coding agents ([FDS-AGENT.SKILLINSTALL-01](AGENT.SKILLINSTALL.md)). Without the list from the client, it offers none that concerns another specification, nor Close. While an edit is being saved, these are disabled.
3. When the user selects one of these, the page keeps its unsaved edits ([FDS-EDIT.KEEP-01](EDIT.KEEP.md)), and posts the choice, as JSON, to the window through the channel of the web view: `start`, `open`, `{"recent": PATH}` or `close`. The client takes a message only from the address of the page on display.
4. For New and Open, the client shows the dialog of the system that asks for a directory or a main file, and goes on as from its welcome page ([FDS-EDIT.WELCOME-01](EDIT.WELCOME.md), [FDS-EDIT.NEWSPEC-04](EDIT.NEWSPEC.md)). For one opened lately, it opens the main file that the path names.
5. Once the other specification is open, the client stops serving the one on display, serves the other on the port that follows from its main file's path, names the window after it, and loads its page in the same web view.
6. For Close, the client stops serving the specification, and shows its welcome page.

**Failures:** where the user leaves a dialog without a choice, the specification on display stays. Where one opened lately cannot be opened, a dialog says why; the client takes it off the list, and the page loads again without it. Where the other specification cannot be served, a dialog says why, and the client shows its welcome page. Where the page finds no channel to a window, as in a web browser, it says that the request was not taken.

**Invariants:**

- The service opens no specification that a request names; the client's process alone does, at its user's choice.
- Each page keeps its unsaved edits under its own origin, so switching loses none, and asks nothing about them.
- The list holds ten paths at most, and none twice.
