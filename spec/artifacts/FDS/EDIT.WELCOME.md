---
version: 1
status: draft
title: The welcome page
relationships:
  satisfy:
  - ADR-EDIT.WELCOME-01
  trace:
  - FDS-ARCH.WINDOW-02
  - FDS-EDIT.NEWSPEC-04
  - FDS-EDIT.SWITCH-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

While no specification is open, the window of the desktop client shows a page where the user chooses one ([ADR-EDIT.WELCOME-01](../ADR/EDIT.WELCOME.md)).

**Steps:**

1. The client shows the page where it starts without a path, where the specification that a path names is not opened ([FDS-ARCH.WINDOW-02](ARCH.WINDOW.md)), and after the user has closed the one on display ([FDS-EDIT.SWITCH-02](EDIT.SWITCH.md)). The window is then named reqman.
2. The page holds a button for New specification… and one for Open specification…, side by side, each with a line on what it asks for: a directory, where reqman writes the files, or a main file. Below them it lists the specifications opened lately, if there are any, each as a button with its title and the path of its main file.
3. The web view asks the client's process for the page, at an address of the client's own, `reqman://localhost/`, which WebView2 has as `http://reqman.localhost/`. The client answers with the page, its script and its icon, and with nothing at any other path. Loaded again, the page shows the list as it is then.
4. When the user presses a button, the page posts the choice to the window in the form of [FDS-EDIT.SWITCH-02](EDIT.SWITCH.md): `start`, `open` or `{"recent": PATH}`. The client shows the dialog of the system over the window, starts the specification or opens it ([FDS-EDIT.NEWSPEC-04](EDIT.NEWSPEC.md)), and loads its page in place of this one.

**Failures:** where the user leaves a dialog without an answer, the page stays. Where a specification cannot be started, opened or served, a dialog says why, and the page stays; one of those opened lately that cannot be opened leaves the list.

**Invariants:**

- A title or a path shows on the page as it is written, and none of it becomes markup. The page runs its own script alone, and loads nothing from elsewhere.
- The client takes a choice from the page on display alone, and one at a time: until it is done with one, it takes no other.
- The web view's history leads back to no page that is gone: not from a specification to this page, nor from this page to one that was closed.
