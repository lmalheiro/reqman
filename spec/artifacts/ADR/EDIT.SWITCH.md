---
version: 2
status: draft
title: Specifications switched in a window
relationships:
  satisfy:
  - FRE-EDIT.SWITCHIN-01
  - FRE-EDIT.SWITCHLAST-01
  - FRE-EDIT.SWITCHGONE-01
  - FRE-EDIT.SWITCHCLOSE-02
  trace:
  - ADR-ARCH.CLIENTS-01
  - ADR-EDIT.KEEP-01
  - ADR-EDIT.NEWSPEC-03
coverage:
  satisfy:
  - FDS
---

**Decision:** the desktop client turns its window from one specification to another when its page asks, from a menu of the project in the bar at the top of the page.

- The menu of the project stands first in the bar, in every client. In each, it offers the PDF of the last build ([ADR-VIEW.DOWNLOAD-03](VIEW.DOWNLOAD.md)) and, to whoever may edit the specification, a build of the next ([ADR-VIEW.BUILD-01](VIEW.BUILD.md)). To the user of the workstation, it offers the skills for their coding agents ([ADR-AGENT.SKILLS-01](AGENT.SKILLS.md)). In the desktop client, it also offers to start a specification, to open one, to open one of those opened lately, and to close the one on display.
- The page asks its window, not the service: the web view carries the request to the client's process, which takes it only from the page that it serves. The service, which a shared editor opens to other people, opens no specification that a request names.
- The client opens the other specification, stops serving the one on display, and serves the other in the same web view, on the port that follows from its main file's path ([FDS-ARCH.WINDOW-02](../FDS/ARCH.WINDOW.md)). Each page keeps its unsaved edits under its own origin ([ADR-EDIT.KEEP-01](EDIT.KEEP.md)), so the client asks nothing about them ([FRE-EDIT.SWITCHIN-01](../FRE/EDIT.SWITCHIN.md)).
- The client keeps the list of those opened lately in a file of its own, in reqman's directory of the user's data, and gives it to the page with the index ([FRE-EDIT.SWITCHLAST-01](../FRE/EDIT.SWITCHLAST.md)). It takes off the list one that fails to open ([FRE-EDIT.SWITCHGONE-01](../FRE/EDIT.SWITCHGONE.md)).
- Closing a specification leads to the page that the client starts with ([FRE-EDIT.SWITCHCLOSE-02](../FRE/EDIT.SWITCHCLOSE.md), [ADR-EDIT.WELCOME-01](EDIT.WELCOME.md)).

**Context:** [HLR-EDIT.SWITCH-01](../HLR/EDIT.SWITCH.md). The desktop client is a window whose web view shows the editor's page ([ADR-ARCH.CLIENTS-01](ARCH.CLIENTS.md)). The web client and a shared editor serve one specification, chosen where the service starts, to users who may not reach the machine's other files.

**Alternatives:**

- A menu bar of the window, from the system: where users of desktop programs look first, but the page would stand under two bars, one of which the web client lacks, and the menus would be built twice, for Linux and for Windows.
- A request of the service that opens the specification that it names: one way for every client, but a shared editor would open, for anybody signed in, files of the machine that its owner did not choose.
- A window for each specification: two specifications side by side, but one process serving several pages, and more windows to keep track of.
- The list kept in the web view's storage: no file of the client's, but each origin has its own storage, and the port follows the specification, so each page would see a list of its own.
- A question about unsaved edits before switching: what users of other editors expect, but the edits are kept anyway, and come back with the specification.

**Consequences:** the web client and a shared editor offer the PDF and its build alone in the menu. A request that the window does not take is lost, and the page says so. The list names paths of the machine, which only the client's own user sees. A specification that has moved stays on the list until it is chosen. Opening another stops the server of the first, so a request that it was answering at that moment fails.
