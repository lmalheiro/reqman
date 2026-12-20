---
version: 2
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

1. Add a satisfy relationship between two artifacts of the requirement role, and refine relationships from a decision to a decision and from a design to a decision. Expect the first alone reported. In the project's settings, allow the first and refuse the last. Expect the last alone reported ([FRE-CHECK.ROLES-01](../FRE/CHECK.ROLES.md)).
2. Add relationships that close a cycle of three artifacts, through deriveReqt and refine. Expect the cycle reported, with its artifacts and relationships in their order along it ([FRE-CHECK.CYCLE-01](../FRE/CHECK.CYCLE.md)).
3. Alter a word of a copy's body. Expect the copy reported, with the differences from its master shown as those between two versions ([FRE-CHECK.COPYDIFF-01](../FRE/CHECK.COPYDIFF.md)).
