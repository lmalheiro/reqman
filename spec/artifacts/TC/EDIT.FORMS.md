---
version: 2
status: draft
title: Forms and index of the editor
relationships:
  verify:
  - FRE-EDIT.ATTRIBUTES-01
  - FRE-EDIT.LINKS-01
  - SDS-EDIT.CLIENTINDEX-03
coverage:
  satisfy:
  - IMP
---

**Method:** client, with the desktop and the web client.

**Steps:**

1. Add an artifact. Expect its type, stereotype and status offered as lists that hold exactly the values that the project allows, and its SUBID and title as fields of plain text ([FRE-EDIT.ATTRIBUTES-01](../FRE/EDIT.ATTRIBUTES.md)).
2. Add a relationship, choosing its kind and its target; an obligation, choosing its kind and a type; another, choosing its kind and an artifact, with a note; and a terminal marker with a reason. Remove the relationship. Expect the artifact to hold both obligations, the note and the marker, and not the relationship ([FRE-EDIT.LINKS-01](../FRE/EDIT.LINKS.md)).
3. Read the index that the client holds once the project is open. Expect each artifact's identifier, type, stereotype, status, title, relationships, obligations, terminal marker and ranges, no body, and the interface artifacts of each dependency ([SDS-EDIT.CLIENTINDEX-03](../SDS/EDIT.CLIENTINDEX.md)).
4. Accept a change set from another client. Expect the index updated from the event, and equal to the index that a client which opens the project afresh loads ([SDS-EDIT.CLIENTINDEX-03](../SDS/EDIT.CLIENTINDEX.md)).
