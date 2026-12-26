---
version: 2
status: draft
title: Switching specifications
relationships:
  satisfy:
  - ADR-EDIT.SWITCH-02
  trace:
  - FDS-ARCH.WINDOW-01
  - FDS-EDIT.NEWSPEC-03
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
2. The menu of the project, first in the bar at the top, offers: New specification…, Open specification…, the specifications opened lately, under their title and the path of their main file, Close, the PDF ([FDS-VIEW.DOWNLOAD-03](VIEW.DOWNLOAD.md)), and its build ([FDS-VIEW.BUILD-01](VIEW.BUILD.md)). Without the list from the client, it offers the last two alone. While an edit is being saved, the others are disabled.
3. When the user selects one of these others, the page keeps its unsaved edits ([FDS-EDIT.KEEP-01](EDIT.KEEP.md)), and posts the choice, as JSON, to the window through the channel of the web view: `start`, `open`, `{"recent": PATH}` or `close`. The client takes a message only from the address of the page that it serves.
4. For New and Open, the client shows the dialog of the system that asks for a directory or a main file, and goes on as at its start ([FDS-ARCH.WINDOW-01](ARCH.WINDOW.md), [FDS-EDIT.NEWSPEC-03](EDIT.NEWSPEC.md)). For one opened lately, it opens the main file that the path names.
5. Once the other specification is open, the client stops serving the one on display, serves the other on the port that follows from its main file's path, names the window after it, and loads its page in the same web view.
6. For Close, the client stops serving the specification, empties the web view, and asks as at its start for a main file, or else for a directory to start one in. Where the user chooses neither, the client ends.

**Failures:** where the user leaves a dialog without a choice, the specification on display stays. Where one opened lately cannot be opened, a dialog says why; the client takes it off the list, and the page loads again without it. Where the other specification cannot be served, a dialog says why, and the client asks as at its start. Where the page finds no channel to a window, as in a web browser, it says that the request was not taken.

**Invariants:**

- The service opens no specification that a request names; the client's process alone does, at its user's choice.
- Each page keeps its unsaved edits under its own origin, so switching loses none, and asks nothing about them.
- The list holds ten paths at most, and none twice.
