---
version: 2
status: draft
title: Offers for a reference
relationships:
  verify:
  - FRE-EDIT.OFFER-01
  - FRE-EDIT.PICK-01
coverage:
  satisfy:
  - IMP
---

**Method:** client, with the desktop and the web client.

**Setup:** the sample project, which depends on a release of another project, each holding artifacts whose identifier or title holds `sync` in various letter cases, and others that do not.

**Steps:**

1. In a body, start a link and type `SyNc`. Expect offered each artifact of the project, and of the other project's interface, whose identifier or title holds `sync`, letter case aside, each with its identifier, title, type and status, and no other artifact ([FRE-EDIT.OFFER-01](../FRE/EDIT.OFFER.md)).
2. Pick an offered artifact at version 03. Expect a link that gives its identifier at version 03, and that the preview shows as a link to it ([FRE-EDIT.PICK-01](../FRE/EDIT.PICK.md)).
