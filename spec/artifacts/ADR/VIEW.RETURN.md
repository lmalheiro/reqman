---
version: 1
status: draft
title: History and pins in the browser
relationships:
  satisfy:
  - FRE-VIEW.BACK-01
  - FRE-VIEW.FORWARD-01
  - FRE-VIEW.PIN-01
  - FRE-VIEW.UNPIN-01
  - FRE-VIEW.PINBAR-01
  - FRE-VIEW.PINKEPT-01
  trace:
  - ADR-VIEW.WORKSPACE-01
  - ADR-EDIT.KEEP-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** a client goes back and forth along the browser's own history of its addresses, and keeps the pins in the browser's storage.

- Going back leads, through the browser's history of the page's addresses ([FRE-VIEW.ADDRESS-01](../FRE/VIEW.ADDRESS.md)), to the latest earlier view that displays another artifact or section; going forward, to the next later one ([FRE-VIEW.BACK-01](../FRE/VIEW.BACK.md), [FRE-VIEW.FORWARD-01](../FRE/VIEW.FORWARD.md)). The browser does not tell a page what its history holds, so the page numbers each entry that it adds, and notes for the browser's tab what each one displays. The page's buttons and the browser's then move along one history: the page's from artifact to section, the browser's from view to view.
- The pins stand in the bar at the top of the page, where they take none of the room of the three parts. In a window too narrow for that, they take a line of their own under it, only while there is a pin ([FRE-VIEW.PINBAR-01](../FRE/VIEW.PINBAR.md)). The head of the panel offers to pin what it displays, and each pin has its cross ([FRE-VIEW.PIN-01](../FRE/VIEW.PIN.md), [FRE-VIEW.UNPIN-01](../FRE/VIEW.UNPIN.md)).
- The browser keeps the pins in its storage, under the name of the specification and of the user, as it keeps the unsaved edits ([ADR-EDIT.KEEP-01](EDIT.KEEP.md), [FRE-VIEW.PINKEPT-01](../FRE/VIEW.PINKEPT.md)).

**Context:** [HLR-VIEW.VISITS-01](../HLR/VIEW.VISITS.md) and [HLR-VIEW.PINS-01](../HLR/VIEW.PINS.md). The browser's back button already goes through every view, the turns of the graph included ([ADR-VIEW.WORKSPACE-01](VIEW.WORKSPACE.md)), and a window without the browser's bar, such as a shell or a web application on a phone, has none.

**Alternatives:**

- A history of the page's own, apart from the browser's: simpler to keep, but the page's back button and the browser's would lead to different places.
- The browser's back button alone, with no turn of the graph added to its history: nothing to keep, but a reader could not go back to an extent of the graph that they chose, nor go back at all where the browser shows no bar.
- Pins in the project's files, such as `reqman.toml`: they would follow their user to another machine, but a reader may not write the files, and one user's pins would be in every other user's way.
- Pins kept by the service: they would follow their user too, but the editor has no service yet, and each pin would cross the network.
- Pins in the list on the left: room for whole titles, but out of view whenever another part is in front in a narrow window, and in the way of the outline.

**Consequences:** pins stay in the browser in which they were made, and are lost with its storage. The way back lasts as long as the browser's tab, and reaches as far as the fifty entries that a browser keeps of a tab's history: the page keeps notes of no more. A new tab starts with no way back.
