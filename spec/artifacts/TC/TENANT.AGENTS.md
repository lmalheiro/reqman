---
version: 2
status: draft
title: Agents' credentials and limits
relationships:
  verify:
  - FRE-TENANT.AGENTCRED-01
  - FRE-TENANT.AGENTSCOPE-01
  - FRE-TENANT.AGENTREVOKE-01
  - FDS-TENANT.SIGNIN-02
coverage:
  satisfy:
  - IMP
---

**Method:** API, with the identity provider of the fixtures, and on a workstation.

**Steps:**

1. As an agent, request a device code with permissions to read and to write; as the user, approve reading alone. Expect a token that names the agent and the user, other than the user's own session secret ([FRE-TENANT.AGENTCRED-01](../FRE/TENANT.AGENTCRED.md), [FDS-TENANT.SIGNIN-02](../FDS/TENANT.SIGNIN.md)).
2. On a workstation, request a device code as an agent, and approve it with the reqman program's command. Expect a token that names the agent and the workstation's user ([FDS-TENANT.SIGNIN-02](../FDS/TENANT.SIGNIN.md)).
3. With the token, read an artifact and submit a change set. Expect the read served and the submission refused ([FRE-TENANT.AGENTSCOPE-01](../FRE/TENANT.AGENTSCOPE.md)).
4. Revoke the agent between two of its requests. Expect the second refused ([FRE-TENANT.AGENTREVOKE-01](../FRE/TENANT.AGENTREVOKE.md)).
