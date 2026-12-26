---
version: 1
status: draft
title: A page before any specification
relationships:
  satisfy:
  - FRE-EDIT.NEWCHOICE-01
  - FRE-EDIT.SWITCHCLOSE-02
  trace:
  - ADR-ARCH.CLIENTS-01
  - ADR-EDIT.NEWSPEC-03
  - ADR-EDIT.SWITCH-02
coverage:
  satisfy:
  - FDS
---

**Decision:** while the desktop client has no specification to display, its window shows a welcome page, where the user chooses one.

- The page offers to start a specification, to open one, and to open one of those opened lately ([FRE-EDIT.SWITCHLAST-01](../FRE/EDIT.SWITCHLAST.md)), in the words and in the order of the menu of the project ([ADR-EDIT.SWITCH-02](EDIT.SWITCH.md)).
- It comes before every dialog of the system. The client asks for a file or a directory only after the user's choice, and a dialog left without an answer leads back to the page ([FRE-EDIT.NEWCHOICE-01](../FRE/EDIT.NEWCHOICE.md)).
- The client shows it at a start without a path, after the user has closed a specification ([FRE-EDIT.SWITCHCLOSE-02](../FRE/EDIT.SWITCHCLOSE.md)), and where the specification that the client starts with cannot be opened. The client ends only with its window.
- The page is the client's own. Its process hands the page to the web view, and no server runs meanwhile.

**Context:** [HLR-EDIT.NEWSPEC-02](../HLR/EDIT.NEWSPEC.md), and the stakeholder's request for both choices at the beginning. The client's window hosts a web view ([ADR-ARCH.CLIENTS-01](ARCH.CLIENTS.md)). The editor's server serves one specification, which it takes when it starts.

**Alternatives:**

- A dialog that asks for a main file, then the offer of a new specification to whoever leaves it without an answer, as up to version 0.3 of reqman: nothing to build, but the second choice hides behind a refusal of the first.
- A dialog with a button for each choice, before those of the system: less to build than a page, but it has no room for the specifications opened lately, and comes up again after each dialog that the user leaves. On Windows, a plain dialog names its own buttons, such as Yes and No.
- The editor's page, with nothing in it but its menu of the project: one page to maintain, but its server, its outline and its graph each take a specification for granted.
- The specification opened last, displayed at once: no choice for whoever works on one alone, but none for the others either, and a wait before they can turn away from it.

**Consequences:** whoever opens a specification takes one step more than before, but a single one for each of those opened lately. The client no longer ends when a dialog is left without an answer. The page repeats the look and the words of the editor's, so a change of these must reach it too.
