---
version: 1
status: draft
title: Drawing a passage with LaTeX
relationships:
  satisfy:
  - ADR-INTEROP.FORMAT-02
  - ADR-EDIT.EDITOR-02
  - ADR-VIEW.PUBLISH-02
  - REQ-INTEROP.SANDBOX-01
  trace:
  - FDS-INTEROP.READ-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

LaTeX draws each passage that reqman does not render itself, such as a diagram or a formula, alone and as a picture, for the editor's preview and for the HTML of a published document ([ADR-INTEROP.FORMAT-02](../ADR/INTEROP.FORMAT.md)).

**Steps:**

1. Take the passage's source without its comments, each line in its place. A figure leaves the float that holds it, with its caption and its label left to the text around it.
2. Read the main file's preamble once, and keep what LaTeX then holds as a format, from which each drawing starts until the preamble, or a file that it read, changes.
3. Set the passage alone, on a page as large as what it shows, and make the page an SVG with `pdftocairo`.
4. Take from the file that SyncTeX writes the line of the source from which each text of the picture comes, so that the author goes from the picture to its source and back.
5. Keep the picture under its source, so that a passage is drawn again only once it changes.

**Confinement:** LaTeX works in a directory made for the run, which reqman removes afterwards. It is started so that it runs no other program, opens no file by an absolute path or above the directories that it is given, and is stopped after 20 seconds. Where a service runs it for several accounts, the run also has only the files of the one specification and of the TeX installation in view, and no network ([REQ-INTEROP.SANDBOX-01](../REQ/INTEROP.SANDBOX.md)).

**Failures:** where LaTeX stops at an error, reqman shows its message, with the line of the passage, and the passage's source in the place of the picture. Where the machine lacks LaTeX or `pdftocairo`, reqman shows the source, and names what is missing; everything else works.
