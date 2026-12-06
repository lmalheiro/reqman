---
version: 1
status: draft
title: Approving agents' changes
relationships:
  verify:
  - FRE-AGENT.APPROVER-01
  - FRE-AGENT.APPROVALFOCUS-01
  - FRE-AGENT.APPROVALREPO-01
coverage:
  satisfy:
  - IMP
---

**Method:** API; surfaces, for the CI check, with a code host in the fixtures.

**Steps:**

1. Submit, as an agent, a change set that alters an accepted artifact, and approve it as the agent, as a reader, and as the user for whom the agent acts, who is a reviewer. Expect the first two refused, and the third recorded as the human user's approval that the agent's change needs ([FRE-AGENT.APPROVER-01](../FRE/AGENT.APPROVER.md)).
2. Open, as a reviewer, a change set waiting for approval that alters an accepted artifact and sets another to accepted. Expect both shown as needing approval, each with its reason ([FRE-AGENT.APPROVALFOCUS-01](../FRE/AGENT.APPROVALFOCUS.md)).
3. Open a pull request whose commits name an agent as co-author and alter an accepted artifact. Expect its check failed; approved by a user whom the project file does not list, still failed; approved by a listed approver, passed; and failed again after a further push ([FRE-AGENT.APPROVALREPO-01](../FRE/AGENT.APPROVALREPO.md)).
