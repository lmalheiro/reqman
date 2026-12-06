---
version: 1
status: draft
title: Accounts, projects and shares
relationships:
  verify:
  - FRE-TENANT.NEWACCOUNT-01
  - FRE-TENANT.NEWPROJECT-01
  - FRE-TENANT.NOTFOUND-01
  - FRE-TENANT.SCOPED-01
  - FRE-TENANT.UNSHARE-01
coverage:
  satisfy:
  - IMP
---

**Method:** API.

**Steps:**

1. As the operator, create an account naming its administrator, and, as another user, try the same. Expect the first created and the second refused ([FRE-TENANT.NEWACCOUNT-01](../FRE/TENANT.NEWACCOUNT.md)).
2. As the administrator, create a project, and, as a maintainer who is not an administrator, try the same. Expect the first created and the second refused ([FRE-TENANT.NEWPROJECT-01](../FRE/TENANT.NEWPROJECT.md)).
3. Request a project of an account of which the user is not a member, and a project that does not exist. Expect the same status and body ([FRE-TENANT.NOTFOUND-01](../FRE/TENANT.NOTFOUND.md)).
4. Search, list projects and request a report, as a user of one account, when projects of two accounts hold the term. Expect nothing of the other account ([FRE-TENANT.SCOPED-01](../FRE/TENANT.SCOPED.md)).
5. Withdraw a share of a release. Expect a new dependency on it refused, and the projects that depend on it still reading its interface ([FRE-TENANT.UNSHARE-01](../FRE/TENANT.UNSHARE.md)).
