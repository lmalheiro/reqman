---
version: 1
status: draft
title: Sharing a release
relationships:
  verify:
  - UC-TENANT.SHARE-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Steps:**

1. Main flow, step 1: as the supplier's administrator, share the interface of release 3.1 with the customer's account. Expect it shared.
2. Main flow, step 2: as the customer's author, declare a dependency on 3.1 and derive a requirement from its interface. Expect both accepted, and nothing else of the supplier's account in the author's lists or searches.
3. Main flow, step 3: withdraw the share. Expect the customer's dependency kept, and a new dependency on 3.1 refused.
