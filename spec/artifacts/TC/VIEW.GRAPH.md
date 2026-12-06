---
version: 1
status: draft
title: Drawing the graph
relationships:
  verify:
  - FRE-VIEW.NOTATION-01
  - FRE-VIEW.DETAIL-01
  - FRE-VIEW.NOCOLOUR-01
  - SDS-VIEW.SCENE-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, with the desktop and the web client; crate tests of the front end.

**Steps:**

1. Open the sample project's graph. Expect each artifact drawn with its identifier, title and type; each relationship as an arrow from its source to its target, labelled with its kind; and each conflict as a line between its two artifacts ([FRE-VIEW.NOTATION-01](../FRE/VIEW.NOTATION.md)).
2. Select an artifact. Expect its full content beside the graph ([FRE-VIEW.DETAIL-01](../FRE/VIEW.DETAIL.md)).
3. Draw the graph in a build for tests in which every mark has the same colour. Expect each status, suspect, conflict and unmet obligation still told apart by its shape or its word ([FRE-VIEW.NOCOLOUR-01](../FRE/VIEW.NOCOLOUR.md)).
4. Zoom out from cards to shapes to dots. Expect each level of detail at its zoom, and text that stays sharp at each zoom ([SDS-VIEW.SCENE-01](../SDS/VIEW.SCENE.md)).
5. Zoom and pan for ten seconds in a build that counts its work. Expect no frame to lay out, write a buffer or allocate memory, and each frame to draw only the cells in view ([SDS-VIEW.SCENE-01](../SDS/VIEW.SCENE.md)).
6. Point at nodes and edges. Expect the grid index to find the one under the pointer, and the accessibility description to list the artifacts in view with their marks and relationships ([SDS-VIEW.SCENE-01](../SDS/VIEW.SCENE.md)).
