---
version: 2
status: draft
title: Tools, commands and refusals
relationships:
  verify:
  - FRE-AGENT.DESCRIBE-01
  - FRE-AGENT.VIEWDATA-01
  - FRE-AGENT.REFUSAL-01
  - SDS-AGENT.SURFACES-02
coverage:
  satisfy:
  - IMP
---

**Method:** surfaces.

**Steps:**

1. List the MCP tools through `reqman mcp` and through the endpoint `/mcp`. Expect one tool per operation of the OpenAPI document, named after its group and verb, with its summary, description and input schema ([FRE-AGENT.DESCRIBE-01](../FRE/AGENT.DESCRIBE.md), [SDS-AGENT.SURFACES-02](../SDS/AGENT.SURFACES.md)).
2. Name two groups in the server's settings. Expect only their tools, and the tool that lists every group with its operations ([SDS-AGENT.SURFACES-02](../SDS/AGENT.SURFACES.md)).
3. Request the help of each command. Expect its inputs and outputs described ([FRE-AGENT.DESCRIBE-01](../FRE/AGENT.DESCRIBE.md)).
4. Request a graph view and a sequence diagram as an agent. Expect their elements and relationships as structured text ([FRE-AGENT.VIEWDATA-01](../FRE/AGENT.VIEWDATA.md)).
5. Request an operation that the agent's role does not allow, and submit a change set that breaches a blocking rule. Expect each refused, with a problem detail that names the role or the rule ([FRE-AGENT.REFUSAL-01](../FRE/AGENT.REFUSAL.md)).
6. Run a command that succeeds, one refused, one with a usage error, and one with the service stopped. Expect four distinct exit statuses; and the commands that read a working copy, `check`, `fix`, `import`, `migrate` and `skills` to work without a service ([SDS-AGENT.SURFACES-02](../SDS/AGENT.SURFACES.md)).
