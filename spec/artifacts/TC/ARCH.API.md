---
version: 1
status: draft
title: The HTTP API and its description
relationships:
  verify:
  - REQ-ARCH.API-01
  - SDS-ARCH.API-01
coverage:
  satisfy:
  - IMP
---

**Method:** API; inspection, with scripted steps.

**Steps:**

1. Generate the OpenAPI document from the service's code, and compare it with the repository's, with the one the release publishes, and with the one the service serves at `/api/v1/openapi.json`. Expect the four equal, and valid against OpenAPI 3.1; change an operation without the document, and expect continuous integration to fail ([REQ-ARCH.API-01](../REQ/ARCH.API.md), [SDS-ARCH.API-01](../SDS/ARCH.API.md)).
2. Record the operations that the clients, the MCP server and the commands call in their tests. Expect each in the document ([REQ-ARCH.API-01](../REQ/ARCH.API.md)).
3. Expect each operation with its identifier of group and verb, a summary, a description, the schemas of its inputs and outputs, its errors and its permission; and each refusal a problem detail of RFC 9457 that names the rule or the permission ([SDS-ARCH.API-01](../SDS/ARCH.API.md)).
4. Send a write twice with the same idempotency key. Expect it performed once, and the same answer to both ([SDS-ARCH.API-01](../SDS/ARCH.API.md)).
5. Page through a list while items are added. Expect each item that was there at the start once ([SDS-ARCH.API-01](../SDS/ARCH.API.md)).
6. Request a publication. Expect a job at once, followed through events of the channel, each with a sequence number, a kind, its project and its content ([SDS-ARCH.API-01](../SDS/ARCH.API.md)).
