---
version: 2
status: draft
title: MCP tools and commands
relationships:
  satisfy:
  - ADR-AGENT.PROTOCOL-01
  - REQ-AGENT.ANYAGENT-01
  trace:
  - SDS-ARCH.API-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The MCP server and the reqman program's commands are generated from the OpenAPI document of [SDS-ARCH.API-01](ARCH.API.md), so that each operation reaches agents in the same three ways ([ADR-AGENT.PROTOCOL-01](../ADR/AGENT.PROTOCOL.md)).

**Elements:**

- MCP tools: one per operation, named after its group and its verb, such as `changesets_accept`, with the operation's summary and description, and an input schema made of its parameters and of its body's schema. A tool's result is the operation's response; a refusal is a tool error that carries the problem detail.
- The MCP server's transports: the standard input and output of `reqman mcp`, which an agent's host starts, and the endpoint `/mcp` of the service. Both call the API with the agent's token.
- Groups: the server lists the tools of the groups that its settings name, all by default, and offers a tool that lists every group with its operations.
- Commands: `reqman GROUP VERB`, with the path's parameters as arguments, and the other inputs as options or as a JSON file. A command writes the operation's Markdown where the operation returns some, and JSON otherwise. Its exit status tells success, a refusal, a usage error and an unreachable service apart.
- Commands that work without a service: `show`, `search`, `overview`, `impact` and `rules`, which read a working copy; `check`, `fix`, `import` and `migrate`, on one; `skills`, which installs and updates reqman's skills in it ([FDS-AGENT.SKILLINSTALL-01](../FDS/AGENT.SKILLINSTALL.md)); `serve`, which is the service; and the operator's commands, which work on the store.
