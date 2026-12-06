---
version: 1
status: draft
title: Drafting artifacts with an agent
relationships:
  verify:
  - UC-AGENT.DRAFT-01
coverage:
  satisfy:
  - IMP
---

**Method:** acceptance; the agent is a test client that calls the MCP server.

**Steps:**

1. Main flow, steps 1 and 2: as the agent, request the authoring rules and a high-level requirement's context. Expect each rule with its explanation and whether it blocks, and the notes of the obligations that name artifacts still to write.
2. Main flow, step 3: draft the requirements in a change set, with a breach, and request the checks. Expect the breach as text; remove it.
3. Main flow, steps 4 and 5: alter an accepted requirement, set another to accepted, and submit. Expect the change set unaccepted, and the two artifacts shown to the author as needing approval, each with its reason.
4. Main flow, step 6: as the author, approve the change set. Expect it accepted.
5. Alternative flow at step 3: request an operation that the author's roles do not allow. Expect it refused, naming the role.
6. Alternative flow at step 6: reject the alteration of the accepted requirement. Expect the change set unaccepted until the agent withdraws it, and accepted after.
