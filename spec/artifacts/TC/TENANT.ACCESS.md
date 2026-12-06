---
version: 1
status: draft
title: Working in an account's project
relationships:
  verify:
  - UC-TENANT.ACCESS-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance.

**Setup:** a user who belongs to two accounts, as an author in a project of the first, and a third account.

**Steps:**

1. Main flow, step 1: sign in once. Expect the projects of both accounts, each with its account.
2. Main flow, step 2: write a change set, and list the operations allowed. Expect the change set written, and no approval among the operations.
3. Main flow, step 3: search for a term that projects of all three accounts hold. Expect results from the projects the user may read alone.
4. Main flow, steps 4 and 5: let an agent act for the user, restricted to reading. Expect its reads served and its change set refused, with the reason.
5. Main flow, step 6: revoke the agent. Expect its next request refused.
6. Alternative flow, third account: request a project of the third account. Expect the answer given for a project that does not exist.
7. Alternative flow, beyond the user's roles: as an agent allowed every operation of the user, request an approval. Expect it refused.
