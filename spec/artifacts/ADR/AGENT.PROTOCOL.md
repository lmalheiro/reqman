---
version: 1
status: draft
title: HTTP API, MCP server and CLI
relationships:
  satisfy:
  - HLR-AGENT.ACCESS-01
  - FRE-AGENT.DESCRIBE-01
  - FRE-AGENT.VIEWDATA-01
  - FRE-AGENT.REFUSAL-01
  trace:
  - ADR-ARCH.TIERS-01
coverage:
  satisfy:
  - SDS
---

**Decision:** agents reach the same operations in three ways:

- the HTTP API that the clients use ([ADR-ARCH.TIERS-01](ARCH.TIERS.md)), with JSON bodies, which an OpenAPI document describes: each operation with its inputs, its outputs and its errors ([FRE-AGENT.DESCRIBE-01](../FRE/AGENT.DESCRIBE.md));
- a Model Context Protocol (MCP) server, which offers each operation of the API as a tool, with the description and the schema of its inputs taken from the OpenAPI document;
- the `reqman` command-line program, the successor of the predecessor's reqman-context script, whose commands are the operations of the API, and which also checks a working copy without a service ([ADR-CHECK.CI-02](CHECK.CI.md)).

A view that a client draws as a graph or a diagram is returned as JSON: its elements, their relationships and their marks ([FRE-AGENT.VIEWDATA-01](../FRE/AGENT.VIEWDATA.md)). A refusal is returned as a problem detail of RFC 9457 that names the rule or the role that refused the request ([FRE-AGENT.REFUSAL-01](../FRE/AGENT.REFUSAL.md)).

**Context:** [HLR-AGENT.ACCESS-01](../HLR/AGENT.ACCESS.md) gives agents every operation that a client offers, and its note names MCP and a command-line interface like the predecessor's among the candidates. Agents that work in a repository with a shell call commands; agents hosted in chat applications and editors call MCP tools.

**Alternatives:**

- MCP alone: the protocol that agent hosts adopt, but agents with a shell, and scripts in continuous integration, are better served by commands, and the clients need an API anyway.
- The command-line program alone: what the predecessor offered, but every call starts a process, and hosts that offer only MCP tools could not reach reqman.
- A GraphQL API: a whole neighbourhood in one query, but a second description of the operations beside the one the clients' API needs.

**Consequences:** the MCP tools and the commands are generated from the OpenAPI document, so the three stay in step: an operation added to the API reaches agents in all three ways, and the tests through the API ([REQ-TEST.OPCOVER-01](../REQ/TEST.OPCOVER.md)) cover what the others call. An MCP server with many tools groups them by domain, so that an agent can list the operations of one domain.
