---
version: 2
status: draft
title: Deployment on Kubernetes
relationships:
  satisfy:
  - ADR-ARCH.TIERS-01
  - REQ-ARCH.CLOUDS-01
  - REQ-ARCH.REPLICA-01
  trace:
  - SDS-ARCH.INSTANCE-01
coverage:
  satisfy:
  - IMP
  verify:
  - TC
---

A cloud deployment runs the service on a Kubernetes cluster, with its store in PostgreSQL ([REQ-ARCH.CLOUDS-01](../REQ/ARCH.CLOUDS.md)). Each release of reqman publishes a container image and the Kubernetes manifests that deploy it.

**Elements:**

- The container image: the reqman program; a TeX installation with the packages that `reqman.sty` needs, and `pdftocairo`, for publishing and drawing ([ADR-VIEW.PUBLISH-03](../ADR/VIEW.PUBLISH.md)); and a directory from which the program loads language extensions. It runs as a user other than the superuser.
- A Deployment of at least two instances, spread over the cluster's nodes, each running `reqman serve`. An instance reports itself ready once it reaches the store, and alive while it answers.
- A Service and an ingress route that spread requests and WebSocket connections over the ready instances, with no affinity to an instance.
- A disruption budget that keeps at least one instance running while the cluster's nodes are maintained, and rolling updates that start each new instance, and wait until it is ready, before stopping an old one.
- A Job that runs `reqman migrate` on the store before the instances of a new release start ([FDS-SCOPE.MIGRATE-01](../FDS/SCOPE.MIGRATE.md)).
- Secrets for the store's address and credentials, the identity provider's client, the code hosts' credentials and the e-mail relay.
- A PostgreSQL database of a version that its project supports: a managed service, or a cluster that the operator runs on nodes where no instance runs. It replicates synchronously to at least one standby on another machine, and commits a transaction only once the primary and a standby have written it, so each committed transaction is on two machines, neither of which runs an instance ([REQ-ARCH.REPLICA-01](../REQ/ARCH.REPLICA.md)). A standby takes over when the primary fails.

**Invariants:** the manifests deploy on the versions of Kubernetes that its project supports at the release's date, and name no facility of one cloud provider. An instance that is being stopped stops taking jobs, and closes its WebSocket connections with the code that tells clients to connect again ([FDS-ARCH.EVENTS-01](../FDS/ARCH.EVENTS.md)).
