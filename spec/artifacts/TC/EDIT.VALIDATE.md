---
version: 2
status: draft
title: Breaches shown while editing
relationships:
  verify:
  - FRE-EDIT.BREACHAT-01
  - FRE-EDIT.BREACHWIDE-01
  - FDS-EDIT.VALIDATE-02
coverage:
  satisfy:
  - IMP
---

**Method:** client, with the desktop and the web client; crate tests of the core library.

**Steps:**

1. Write a SUBID outside the grammar, then a link to an identifier that no artifact has. Expect each breach marked at the field or the passage that holds it, naming its rule ([FRE-EDIT.BREACHAT-01](../FRE/EDIT.BREACHAT.md)).
2. Add a relationship that closes a cycle of derivation through two other artifacts, and remove a relationship that is the only one of the artifact it targets. Expect each breach listed, naming the other artifacts: those of the cycle, and the one left without a relationship ([FRE-EDIT.BREACHWIDE-01](../FRE/EDIT.BREACHWIDE.md)).
3. Make twenty edits in quick succession while a check runs. Expect the breaches shown at the end to be those of the last edit ([FDS-EDIT.VALIDATE-02](../FDS/EDIT.VALIDATE.md)).
4. For each artifact of this specification, check a candidate state of it as the editor does, and the whole state as the checks do. Expect the editor's breaches to be those of the checks that concern the candidate ([FDS-EDIT.VALIDATE-02](../FDS/EDIT.VALIDATE.md)).
