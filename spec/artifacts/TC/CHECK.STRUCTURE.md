---
version: 1
status: draft
title: Relationship rules and copies
relationships:
  verify:
  - FRE-CHECK.ROLES-01
  - FRE-CHECK.CYCLE-01
  - FRE-CHECK.COPYDIFF-01
coverage:
  satisfy:
  - IMP
---

**Method:** crate tests of the core library; API.

**Steps:**

1. Add a satisfy relationship whose source has the requirement role. Expect it reported. Allow that role at the source of satisfy in the project's settings, and expect it no longer reported ([FRE-CHECK.ROLES-01](../FRE/CHECK.ROLES.md)).
2. Add relationships that close a cycle of three artifacts, through deriveReqt and refine. Expect the cycle reported, with its artifacts and relationships in their order along it ([FRE-CHECK.CYCLE-01](../FRE/CHECK.CYCLE.md)).
3. Alter a word of a copy's body. Expect the copy reported, with the differences from its master shown as those between two versions ([FRE-CHECK.COPYDIFF-01](../FRE/CHECK.COPYDIFF.md)).
