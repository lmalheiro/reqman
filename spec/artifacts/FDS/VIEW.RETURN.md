---
version: 1
status: draft
title: Going back and pinning
relationships:
  satisfy:
  - ADR-VIEW.RETURN-01
  trace:
  - SDS-VIEW.WORKSPACE-03
  - FDS-VIEW.NAVIGATE-01
  - FDS-EDIT.KEEP-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The page goes back and forth along the browser's history of its addresses, and keeps the pins in the browser's storage ([ADR-VIEW.RETURN-01](../ADR/VIEW.RETURN.md)).

**Going back and forth:**

1. Each time the page adds an address to the browser's history ([FDS-VIEW.NAVIGATE-01](VIEW.NAVIGATE.md), step 4), it gives the new entry the next number, and notes under that number the artifact or the section that the view displays, if it displays one. Where it replaces an address, it notes what the new one displays under the same number. It keeps the notes of the last fifty entries for the browser's tab, so that they outlast a reload.
2. When the browser goes back or forward, by its own buttons or by the page's, the page takes the number of the entry that the browser reaches as where it stands. An entry without a number is one that the browser added for an address that was typed, and takes the next number. An entry whose number the notes do not hold starts the notes again.
3. The button that goes back leads to the latest earlier entry that displays an artifact or a section other than the one displayed, and that the specification still holds. The button that goes forward leads to the next later such entry, and on to the last of the entries right after it that display the same. The page goes there through the browser's history, as many entries at once as it takes ([FRE-VIEW.BACK-01](../FRE/VIEW.BACK.md), [FRE-VIEW.FORWARD-01](../FRE/VIEW.FORWARD.md)).
4. Each of the two buttons names in its title the artifact or the section that it leads to, and is disabled where it leads nowhere. It takes no second click before the browser arrives.
5. In a narrow window, the view that the browser arrives at brings the panel to the front, as any change of what it displays does.

**Pins:**

1. The head of the panel, for an artifact, its form or a section, has a button that pins what the panel displays, or unpins it if it is pinned. The key P does the same ([FRE-VIEW.PIN-01](../FRE/VIEW.PIN.md), [FRE-VIEW.UNPIN-01](../FRE/VIEW.UNPIN.md)).
2. The pins stand in the bar at the top of the page, after the name of the specification, in the order in which they were pinned. A pin names its artifact by identifier, after a swatch of its type's colour, or its section by the opening words of its title, and its title gives the whole title. The pin of what the panel displays is marked.
3. Selecting a pin displays its artifact or its section as a list does ([FDS-VIEW.NAVIGATE-01](VIEW.NAVIGATE.md)). The small cross beside it unpins it, and changes nothing else.
4. The pins that do not fit the bar scroll along it. Below 900 CSS pixels, they stand in a line of their own under the bar, which shows only while there is a pin ([FRE-VIEW.PINBAR-01](../FRE/VIEW.PINBAR.md)).
5. The browser keeps the pins in its storage, under the main file's path and, where several people share the editor, the user's name, as it keeps the unsaved edits ([FDS-EDIT.KEEP-01](EDIT.KEEP.md)). A pin names an artifact by its type and SUBID, so it leads to the artifact's latest version ([FRE-VIEW.PINKEPT-01](../FRE/VIEW.PINKEPT.md)).

**Failures:** a pin whose artifact or section the specification no longer holds is struck through, and its title says so, until its user unpins it. Where the browser gives no storage, the pins last as long as the page, and the notes of the history as long as its loading.

**Invariants:** where the page's buttons lead, the browser's back and forward buttons lead too, a view at a time: the page has one history.
