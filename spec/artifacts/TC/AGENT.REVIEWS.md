---
version: 1
status: draft
title: Agents' reviews waiting
relationships:
  verify:
  - FRE-AGENT.REVIEWQUEUE-01
  - FRE-AGENT.REVIEWBATCH-01
coverage:
  satisfy:
  - IMP
---

**Method:** API.

**Steps:**

1. As an agent, review three accepted suspect dependents. Expect the three listed as waiting, each with its artifact, the alteration that made it suspect, and the agent's verdict ([FRE-AGENT.REVIEWQUEUE-01](../FRE/AGENT.REVIEWQUEUE.md)).
2. As a human user, approve two and reject one in one action. Expect the first two cleared and the third still suspect; and, when one of the three has been withdrawn meanwhile, none applied ([FRE-AGENT.REVIEWBATCH-01](../FRE/AGENT.REVIEWBATCH.md)).
