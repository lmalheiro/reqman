---
version: 1
status: draft
title: HTTP API and event channel
relationships:
  satisfy:
  - REQ-ARCH.API-01
  - ADR-AGENT.PROTOCOL-01
  - ADR-ARCH.TIERS-01
  - ADR-TENANT.ACCESS-01
  trace:
  - SDS-ARCH.INSTANCE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

The service's interface is one HTTP API under the path `/api/v1`, with JSON bodies, and one WebSocket endpoint for events ([REQ-ARCH.API-01](../REQ/ARCH.API.md), [ADR-AGENT.PROTOCOL-01](../ADR/AGENT.PROTOCOL.md)).

**Elements:**

- Resources: accounts and, within an account, its projects; within a project, its artifacts and their versions, sections, change sets with their edits, verdicts, digests and impact, reviews, findings, conflicts, threads, test runs, releases, rules, views, check reports, agent context, jobs, and the user's permissions. A request that reads a project may name the state it reads: a position of the log, or a release.
- Operations: each has an identifier that names its group and its verb, such as `changesets.accept`, a summary, a description, the schemas of its inputs and outputs, its errors, and the permission it needs ([ADR-TENANT.ACCESS-01](../ADR/TENANT.ACCESS.md)).
- Errors: every refusal is a problem detail of RFC 9457, whose type names the refusal, and whose members name the rule that the request breaches or the permission that it lacks ([FRE-AGENT.REFUSAL-01](../FRE/AGENT.REFUSAL.md)).
- Long operations answer at once with a job, which the client follows through events or by reading the job.
- Writes take an idempotency key. A client that sends a request again, after losing the connection that carried it, sends the same key, and the service performs the operation once.
- Lists are paged by an opaque cursor.
- The event channel, at `/api/v1/events`, carries JSON messages, each with a sequence number, a kind, its project and its content: change sets accepted, notifications, the progress and end of jobs, and the state of the copies' synchronisation.

**Invariants:** the OpenAPI document, in version 3.1 of the specification, is generated from the service's code and kept in the repository. Continuous integration generates it again and fails if the two differ, so the document describes every operation that the service offers. Each release publishes it, and the service serves it at `/api/v1/openapi.json`.
