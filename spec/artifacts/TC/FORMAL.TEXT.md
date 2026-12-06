---
version: 1
status: draft
title: Formal text, statements and links
relationships:
  verify:
  - FRE-FORMAL.VERSIONED-01
  - FRE-FORMAL.STATEMENTS-01
  - FRE-FORMAL.LINK-01
  - FRE-FORMAL.UNLINKED-01
coverage:
  satisfy:
  - IMP
---

**Method:** API.

**Steps:**

1. Alter only the formal text of the model, then of the proof. Expect each artifact at its next version ([FRE-FORMAL.VERSIONED-01](../FRE/FORMAL.VERSIONED.md)).
2. Expect the model's properties and the proof's theorems listed by the names they bear in the formal text ([FRE-FORMAL.STATEMENTS-01](../FRE/FORMAL.STATEMENTS.md)).
3. Write beside a property a marker that names two artifacts. Expect the property linked to both ([FRE-FORMAL.LINK-01](../FRE/FORMAL.LINK.md)).
4. Leave without a marker a property, a theorem that another theorem uses, and a theorem that none uses. Expect the property and the last theorem reported, and not the other ([FRE-FORMAL.UNLINKED-01](../FRE/FORMAL.UNLINKED.md)).
