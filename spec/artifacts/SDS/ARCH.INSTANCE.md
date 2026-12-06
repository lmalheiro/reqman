---
version: 1
status: draft
title: Inside a service instance
relationships:
  satisfy:
  - ADR-ARCH.TIERS-01
  - REQ-ARCH.STATELESS-01
  - REQ-ARCH.MIX-01
  trace:
  - SDS-MODEL.STORE-02
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

An instance of the service is the `reqman serve` command of the reqman program. It holds in memory only what it can rebuild from the store, the connections that clients hold to it, and the requests in progress ([ADR-ARCH.TIERS-01](../ADR/ARCH.TIERS.md)).

**Elements:**

- A request pipeline: the HTTP server, the authentication of [FDS-TENANT.SIGNIN-02](../FDS/TENANT.SIGNIN.md), the authorisation of [FDS-TENANT.AUTHORISE-01](../FDS/TENANT.AUTHORISE.md), and the handler of each operation, which calls the core library and the store.
- An event hub, which holds the clients' WebSocket connections and sends each the events that its user may read ([FDS-ARCH.EVENTS-01](../FDS/ARCH.EVENTS.md)).
- A job runner, which takes jobs from the store's queue ([FDS-ARCH.JOBQUEUE-01](../FDS/ARCH.JOBQUEUE.md)), and the sync workers of the projects whose leases the instance holds ([FDS-INTEROP.SYNC-01](../FDS/INTEROP.SYNC.md)).
- Caches, each keyed by what does not change: the parsed state of a project at a position of its log, the layout of a view of that state, and the model of code of a repository at a revision. An entry leaves its cache when the cache reaches its size, the least recently used first.
- An identity, drawn at random when the instance starts, which names the instance in the leases it takes.

**Invariants:**

- Sessions, tokens, roles, drafts, jobs, leases and events are rows of the store. An instance keeps none of them from one request to the next, other than in a cache entry that the store's data rebuilds ([REQ-ARCH.STATELESS-01](../REQ/ARCH.STATELESS.md)).
- A read is served from the cached state at the head of the project's log, which the store's announcement of an accepted change set replaces, and takes no lock. Only acceptance locks, and only its project's row ([FDS-COLLAB.ACCEPT-01](../FDS/COLLAB.ACCEPT.md)). Reads therefore spread over the instances while writes meet in the store, in the mix of [REQ-ARCH.MIX-01](../REQ/ARCH.MIX.md).
- A read at a named position of the log, or at a release, may be served from a replica of the store that has reached that position.
- An instance that stops, on purpose or not, leaves its jobs and leases to expire, and its clients to connect to another instance.
