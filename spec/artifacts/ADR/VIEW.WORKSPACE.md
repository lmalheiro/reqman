---
version: 1
status: draft
title: One page of three parts
relationships:
  satisfy:
  - FRE-VIEW.FOLLOW-01
  - FRE-VIEW.ADDRESS-01
  - FRE-VIEW.KEYS-01
  - FRE-VIEW.EXTERNAL-01
  - FRE-VIEW.OUTLINE-01
  - FRE-VIEW.LARGE-01
  - FRE-CHECK.GOTO-01
  - HLR-ARCH.PHONE-01
  trace:
  - ADR-ARCH.CLIENTS-01
  - ADR-VIEW.GRAPH-01
coverage:
  satisfy:
  - SDS
  - FDS
---

**Decision:** a client displays a project on one page, in three parts that stay in step.

- On the left are the ways into the specification: a search, the unsaved edits, and the outline of the document ([FRE-VIEW.OUTLINE-01](../FRE/VIEW.OUTLINE.md)), whose place the changes or the breaches can take. In the middle is the graph. On the right is what the user has opened: an artifact, a section, the relationships between two domains, or the form of an edit.
- Wherever an artifact is named, selecting the name opens it on the right, and the graph turns to it ([FRE-VIEW.FOLLOW-01](../FRE/VIEW.FOLLOW.md)). A breach opens with its place in view ([FRE-CHECK.GOTO-01](../FRE/CHECK.GOTO.md)). A diagram that is shown large takes the place of the graph until the user closes it ([FRE-VIEW.LARGE-01](../FRE/VIEW.LARGE.md)).
- The address of the page says what the graph covers and what is open ([FRE-VIEW.ADDRESS-01](../FRE/VIEW.ADDRESS.md)), so the back button, the history and the bookmarks of a browser work as on any page.
- In a window too narrow for three parts, the page shows one at a time, and a bar that leads to the others. Each action brings to the front the part where its outcome shows.
- Each operation has a control that a finger and the keyboard reach. Shortcuts, double clicks, the second button and dragging only shorten the way ([FRE-VIEW.KEYS-01](../FRE/VIEW.KEYS.md)).

**Context:** [HLR-VIEW.NAVIGATE-01](../HLR/VIEW.NAVIGATE.md), [HLR-VIEW.READ-01](../HLR/VIEW.READ.md) and [HLR-ARCH.PHONE-01](../HLR/ARCH.PHONE.md). The three parts answer what there is, where it stands, and what it says. A user goes from one question to the next all the time.

**Alternatives:**

- A page for each artifact, as issue trackers have: easy to link to and to fit to a phone, but at each step the reader loses the graph.
- Windows that the user arranges, as in an editor for code: room for every habit, but more to learn, to keep and to test, and no help on a phone.
- A client of its own for phones: made for their screens, but each operation would be written twice.

**Consequences:** [REQ-ARCH.NARROW-01](../REQ/ARCH.NARROW.md) and [REQ-ARCH.TOUCH-01](../REQ/ARCH.TOUCH.md) bind each view that is added to a client. An address names artifacts without their versions, so it still leads to an artifact that has taken a new one. It holds neither the filters nor the zoom.
