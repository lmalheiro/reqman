---
version: 1
status: draft
title: Identity and provenance of agents
relationships:
  verify:
  - FRE-AGENT.IDENTITY-01
  - FRE-AGENT.REPOPROV-01
coverage:
  satisfy:
  - IMP
---

**Method:** API; surfaces, with a repository in the fixtures.

**Steps:**

1. Submit change sets as two agents that authenticate with two credentials and declare the same name and version. Expect each change set recorded with its own agent, and with the name and version declared ([FRE-AGENT.IDENTITY-01](../FRE/AGENT.IDENTITY.md)).
2. Merge a change whose commits a developer authored, naming an agent as co-author. Expect its change set recorded with the agent as its author, acting for the developer ([FRE-AGENT.REPOPROV-01](../FRE/AGENT.REPOPROV.md)).
