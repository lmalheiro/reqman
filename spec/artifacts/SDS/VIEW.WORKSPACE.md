---
version: 6
status: draft
title: Parts of a client's page
relationships:
  satisfy:
  - ADR-VIEW.WORKSPACE-01
  - ADR-VIEW.RETURN-01
  - ADR-VIEW.DOWNLOAD-02
  - ADR-EDIT.SWITCH-01
  - ADR-EDIT.NARRATIVE-01
  - ADR-EDIT.HELP-01
  - ADR-EDIT.INSERT-01
  - REQ-ARCH.NARROW-01
  - REQ-ARCH.TOUCH-01
  trace:
  - SDS-ARCH.CLIENT-01
  - SDS-VIEW.SCENE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A client's page is made of parts that read one store ([ADR-VIEW.WORKSPACE-01](../ADR/VIEW.WORKSPACE.md)). Each change of the specification or of the address goes through an action of the store. What only concerns the look of the page, such as the artifact under the pointer, a part sets in the store itself.

**Elements:**

- The address: what the graph covers, which is the domains, one domain, the whole project, or what lies around an artifact with a depth and a direction; what is open, which is nothing, an artifact, a new artifact, a section, one of its passages or its title in an edit, or the relationships between two domains; and the page of help that the middle shows, if any. It is written after the sign `#` of the page's address, with artifacts named by type and SUBID.
- The store: the index ([SDS-EDIT.CLIENTINDEX-03](EDIT.CLIENTINDEX.md)), the address, the notes of the browser's history and the pins ([FDS-VIEW.RETURN-01](../FDS/VIEW.RETURN.md)), the filters, the search and its matches, the unsaved edits, the pictures of the diagrams, the choice that a form waits for, the artifact that a pointer carries, the state of the PDF, and what the page tells its user.
- The bar at the top: the menu of the project ([FDS-EDIT.SWITCH-01](../FDS/EDIT.SWITCH.md)) and the menu of help ([FDS-EDIT.HELP-01](../FDS/EDIT.HELP.md)), the name of the specification and of its main file, the buttons that go back and forth, and the pins ([FDS-VIEW.RETURN-01](../FDS/VIEW.RETURN.md)); then the buttons that undo and redo a saved edit, start an artifact, read the files again, list the keys and turn the page light or dark, and the user who is signed in.
- The list, on the left: the search, the unsaved edits, and one of three tabs: the outline, each section opening to its artifacts, where an artifact is started in a section or dragged to another place ([FDS-EDIT.ARRANGE-01](../FDS/EDIT.ARRANGE.md)); the changes, the artifacts new, altered or removed since the accepted state and those that they affect; and the breaches, grouped by rule, the ones that fail the check first. At its foot, whatever is above, stands the state of the PDF ([FDS-VIEW.DOWNLOAD-02](../FDS/VIEW.DOWNLOAD.md)).
- The middle: the graph ([SDS-VIEW.SCENE-01](VIEW.SCENE.md)), the same as a table, a diagram shown large, or a page of help.
- The panel, on the right: the reader of an artifact or a section, the list of relationships between two domains, or the form of an edit: of an artifact, of a section's title, or of one of its passages ([FDS-EDIT.NARRATIVE-01](../FDS/EDIT.NARRATIVE.md)). The text editor of a body or a passage has a bar, with the menu of diagrams ([FDS-EDIT.INSERT-01](../FDS/EDIT.INSERT.md)).
- The bar of a narrow window, with the names of the three parts.
- The menu of an artifact, which the second button of a pointer opens wherever the artifact is named, with what can be done with it. Each of these operations also has a control of its own: in the panel, in the form, or on the artifact's card.
- The keys: those that search, edit, save, start an artifact, move the one that is open in the document, centre the graph, pin what is open, go to the artifact before or after, insert a diagram, and open the help; the arrow keys on the graph; and a list of them all.

**Invariants:**

- The index, the address, the notes of the history, the pins, the filters, the scenes and the proposals need no browser, so their tests run without one.
- Below 900 CSS pixels, the page shows one part. Down to 320, no part is wider than the window ([REQ-ARCH.NARROW-01](../REQ/ARCH.NARROW.md)).
- A gesture is never the only way to an operation ([REQ-ARCH.TOUCH-01](../REQ/ARCH.TOUCH.md)): a relationship that a pointer draws on the graph can be added in the form, an artifact that a pointer drags in the outline can be moved with two fields, and what shows where a pointer rests shows also once the artifact is open.
