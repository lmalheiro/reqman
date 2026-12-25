---
version: 1
status: draft
title: Going about the page of a client
relationships:
  verify:
  - FRE-VIEW.OUTLINE-01
  - FRE-VIEW.FOLLOW-01
  - FRE-VIEW.ADDRESS-01
  - FRE-VIEW.KEYS-01
  - FRE-VIEW.LARGE-01
  - FRE-CHECK.GOTO-01
  - SDS-VIEW.WORKSPACE-06
  - FDS-VIEW.NAVIGATE-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, with the desktop and the web client; crate tests of the front end, for the addresses.

**Steps:**

1. Open the outline. Expect the sections of the document, nested and in its order, each opening to its artifacts ([FRE-VIEW.OUTLINE-01](../FRE/VIEW.OUTLINE.md)).
2. With, in turn, the graph of a domain, the graph around an artifact up to depth three and down the chain, and the whole project, open from a list an artifact that the graph does not show. Expect the graph of its domain, the graph around it with the same depth and direction, and the whole project ([FRE-VIEW.FOLLOW-01](../FRE/VIEW.FOLLOW.md)).
3. For each extent of the graph and each thing that can be open, take the address, and open it in a new window. Expect the same view. Go back through the views, and expect each as it was ([FRE-VIEW.ADDRESS-01](../FRE/VIEW.ADDRESS.md)).
4. Open an address that names an artifact which does not exist. Expect that said, and the rest of the page at work ([FDS-VIEW.NAVIGATE-01](../FDS/VIEW.NAVIGATE.md)).
5. With the keyboard alone, search for an artifact, go from it to the nearest one in each direction, open one, alter its status, and save it. Expect each step to work ([FRE-VIEW.KEYS-01](../FRE/VIEW.KEYS.md)).
6. Select a diagram in a text. Expect it alone, and zoom and pan it. Close it, and expect the graph ([FRE-VIEW.LARGE-01](../FRE/VIEW.LARGE.md)).
7. Select a breach of an attribute, of a relationship, of an obligation, of a passage of a body and of the text of a section, with the artifact closed and then open for editing. Expect each in view at its place ([FRE-CHECK.GOTO-01](../FRE/CHECK.GOTO.md)).
8. While a relationship waits for its target, select an artifact in each list. Expect the form to take it, and the view unchanged ([FDS-VIEW.NAVIGATE-01](../FDS/VIEW.NAVIGATE.md)).
