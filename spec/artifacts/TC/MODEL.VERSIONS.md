---
version: 1
status: draft
title: Versions kept and read back
relationships:
  verify:
  - FRE-MODEL.UNDONE-02
  - FRE-MODEL.PAST-01
coverage:
  satisfy:
  - IMP
---

**Method:** API.

**Steps:**

1. Accept a change set whose edits alter an artifact's body and then restore it, and another whose edits alter its title and then restore it. Expect the artifact's version unchanged, and no new version in its history ([FRE-MODEL.UNDONE-02](../FRE/MODEL.UNDONE.md)).
2. Alter an artifact twice, then request its version 01. Expect that version, with the change set that produced it, that change set's author, and the time it was accepted ([FRE-MODEL.PAST-01](../FRE/MODEL.PAST.md)).
3. Alter a section twice, then request its first state. Expect that state, with its change set, author and time ([FRE-MODEL.PAST-01](../FRE/MODEL.PAST.md)).
