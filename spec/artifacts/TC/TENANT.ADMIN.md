---
version: 1
status: draft
title: Administering an account
relationships:
  verify:
  - UC-TENANT.ADMIN-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Steps:**

1. Main flow, steps 1 and 2: as the operator, create an account, naming its administrator, who creates two projects. Expect the account and its two projects.
2. Main flow, step 3: add members, one of whom belongs to another account. Expect that member's roles in the other account unchanged, and a role of their own in this one.
3. Main flow, steps 4 and 5: create the groups Authors and Reviewers, with one member in both, give each group a role in each project, and one member a role directly. Expect each member's roles in each project.
4. Main flow, step 6: remove a member from Reviewers. Expect that group's role gone from the member's next request.
