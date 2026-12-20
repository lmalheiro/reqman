---
version: 1
status: draft
title: Stateless instances, shared store
relationships:
  satisfy:
  - HLR-ARCH.TIERS-01
  - HLR-ARCH.SCALE-01
  - HLR-ARCH.GROW-01
  - HLR-ARCH.FAULT-01
  - HLR-ARCH.DEPLOY-01
coverage:
  satisfy:
  - SDS
---

**Decision:** the service is one Rust program, run as identical instances that keep no state between requests. Specifications, records, sessions and queued work live in a store that the instances share: a PostgreSQL database in a cloud deployment. Clients and agents reach any instance through one HTTP API, spread by a load balancer; each client also holds a WebSocket connection to one instance, which carries events: the change sets that others have accepted, notifications, and the progress of long work. Long work, such as checks of a large specification, impact analysis, graph layout, reading source code and publishing, runs as jobs that any instance takes from a queue in the store. On a single workstation, the same program runs as one process, with an embedded SQLite database as its store.

**Context:** [HLR-ARCH.TIERS-01](../HLR/ARCH.TIERS.md) separates clients from a service, and leaves further tiers to this decision. The service must grow by instances ([HLR-ARCH.SCALE-01](../HLR/ARCH.SCALE.md)) without interrupting clients ([HLR-ARCH.GROW-01](../HLR/ARCH.GROW.md)), survive the failure of an instance ([HLR-ARCH.FAULT-01](../HLR/ARCH.FAULT.md)), and run from one release both on a workstation and in a cloud ([HLR-ARCH.DEPLOY-01](../HLR/ARCH.DEPLOY.md)).

**Alternatives:**

- Instances that each own some projects, held in memory: the fastest reads, but adding or losing an instance moves projects, and their clients with them.
- A replicated state machine inside the service, by a consensus protocol such as Raft: no external database, but reqman would build and operate its own replication, and a workstation would run something else.
- A service per domain: each scaled apart, at the cost of many deployables, and of network calls inside what is one graph of artifacts.

**Consequences:** the store bounds the service's availability, so a cloud deployment uses a replicated PostgreSQL. An instance may cache the specifications it serves, and drops a cache entry when the store announces a change. SQLite and PostgreSQL must pass the same tests. In the bootstrap release the repository holds the specifications ([ADR-ARCH.STORAGE-03](ARCH.STORAGE.md)), and the store keeps only what can be derived again from it. The constraints that this decision brings are [REQ-ARCH.API-01](../REQ/ARCH.API.md), [REQ-ARCH.STATELESS-01](../REQ/ARCH.STATELESS.md), [REQ-ARCH.RESUME-01](../REQ/ARCH.RESUME.md), [REQ-ARCH.JOBS-01](../REQ/ARCH.JOBS.md), [REQ-ARCH.REPLICA-01](../REQ/ARCH.REPLICA.md), [REQ-ARCH.CLOUDS-01](../REQ/ARCH.CLOUDS.md) and [REQ-ARCH.SINGLE-01](../REQ/ARCH.SINGLE.md).
